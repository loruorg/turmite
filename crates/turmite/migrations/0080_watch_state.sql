-- One transaction can pay the deposit addresses of several payments (an exchange that pays many
-- customers at once). Each payment has its own row for it.
DROP INDEX payment_transactions_chain_key;
CREATE UNIQUE INDEX payment_transactions_chain_key ON payment_transactions (payment_id, chain_tx_key);

-- When the watcher last read the chain for a payment. `watch_ended` is set by a read after the one-day
-- window for late deposits, so an outage at the end of the window hides no deposit.
ALTER TABLE payments ADD COLUMN observed_at TIMESTAMPTZ;
ALTER TABLE payments ADD COLUMN watch_ended BOOLEAN NOT NULL DEFAULT false;
UPDATE payments SET watch_ended = true WHERE expires_at + interval '1 day' <= now();
CREATE INDEX payments_watched_idx ON payments (payment_id) WHERE status IN ('expired', 'finished') AND NOT watch_ended;

-- The newest status change whose webhooks are queued. The worker queues the rest after a crash.
ALTER TABLE payments ADD COLUMN notified_seq INTEGER NOT NULL DEFAULT -1;
UPDATE payments SET notified_seq = status_seq;
CREATE INDEX payments_unnotified_idx ON payments (payment_id) WHERE notified_seq < status_seq;

-- Monero view-only wallets that a project replaced. Open payments still go to their subaddresses.
CREATE TABLE retired_monero_wallets (
  retired_wallet_id  BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  project_id         BIGINT NOT NULL REFERENCES projects(project_id) ON DELETE CASCADE,
  network_id         BIGINT NOT NULL REFERENCES network(network_id),
  address            TEXT NOT NULL,
  view_key           BYTEA NOT NULL,
  restore_height     BIGINT NOT NULL,
  retired_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX retired_monero_wallets_project_idx ON retired_monero_wallets (project_id, network_id, retired_at);

CREATE FUNCTION retire_monero_wallet() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO retired_monero_wallets (project_id, network_id, address, view_key, restore_height)
  VALUES (OLD.project_id, OLD.network_id, OLD.address, OLD.view_key, OLD.restore_height);
  RETURN NEW;
END
$$;

CREATE TRIGGER retire_monero_wallet BEFORE UPDATE ON project_wallets
  FOR EACH ROW WHEN (OLD.address IS NOT NULL AND OLD.view_key IS NOT NULL AND OLD.restore_height IS NOT NULL
    AND (OLD.address IS DISTINCT FROM NEW.address OR OLD.restore_height IS DISTINCT FROM NEW.restore_height))
  EXECUTE FUNCTION retire_monero_wallet();

-- A worker that stopped during a sweep left its amount claimed, with no sweep row. Make the row now:
-- the worker checks the balance of the deposit address and sends the funds again when they are still there.
INSERT INTO sweeps (project_id, network_id, asset_network_id, payment_id, from_address, to_address, amount)
SELECT p.project_id, p.network_id, p.asset_network_id, p.payment_id, p.pay_address, COALESCE(w.address, ''), p.swept_gross - s.sent
FROM payments p
JOIN network n ON n.network_id = p.network_id AND n.family IN ('tron', 'solana', 'ton')
LEFT JOIN project_wallets w ON w.project_id = p.project_id AND w.network_id = p.network_id
CROSS JOIN LATERAL (SELECT COALESCE(SUM(amount + network_fee_amount), 0) AS sent FROM sweeps
                    WHERE payment_id = p.payment_id AND status <> 'failed') s
WHERE p.swept_gross > s.sent;
