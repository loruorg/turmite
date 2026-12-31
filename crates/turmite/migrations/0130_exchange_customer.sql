-- Who started a swap. An exchange can forward a question from the authorities, and the shop must be able to answer it.
ALTER TABLE exchange_trades
  ADD COLUMN customer_ip TEXT,
  ADD COLUMN customer_user_agent TEXT,
  ADD COLUMN customer_language TEXT;
CREATE INDEX exchange_trades_trade_id_idx ON exchange_trades (trade_id);
