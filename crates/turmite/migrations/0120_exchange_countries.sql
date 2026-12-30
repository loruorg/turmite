-- Countries whose visitors do not see the exchange option. Two-letter codes, or EUROPE.
ALTER TABLE projects ADD COLUMN exchange_hidden_countries TEXT[] NOT NULL DEFAULT '{}';
