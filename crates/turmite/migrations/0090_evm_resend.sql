-- The call of a sweep transaction, so that the worker can sign it again with the same nonce and a higher fee.
ALTER TABLE evm_txs ADD COLUMN call_to TEXT;
ALTER TABLE evm_txs ADD COLUMN call_data BYTEA;
ALTER TABLE evm_txs ADD COLUMN gas_limit BIGINT;

-- Every signed form of a sweep transaction. All have one nonce, so the chain takes only one of them.
-- `cancels`: an empty transaction that only uses the nonce, because the sweep costs too much now.
CREATE TABLE evm_tx_attempts (
  evm_tx_attempt_id  BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  evm_tx_id          BIGINT NOT NULL REFERENCES evm_txs(evm_tx_id) ON DELETE CASCADE,
  txid               TEXT NOT NULL,
  raw_tx             BYTEA NOT NULL,
  max_fee            NUMERIC(38,0) NOT NULL,
  priority           NUMERIC(38,0) NOT NULL,
  cancels            BOOLEAN NOT NULL DEFAULT false,
  created_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX evm_tx_attempts_tx_idx ON evm_tx_attempts (evm_tx_id, evm_tx_attempt_id);
