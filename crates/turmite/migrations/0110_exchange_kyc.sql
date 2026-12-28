-- A new project starts with the exchanges that ask for no identity check. Existing projects keep their choice.
ALTER TABLE projects ALTER COLUMN exchange_min_kyc SET DEFAULT 'A';
