-- The checkout theme: one JSON document in place of the accent colour and the light/dark choice.
-- NULL is the default theme. theme_css is the project's own CSS, after the theme.

ALTER TABLE projects
  ADD COLUMN theme     JSONB CHECK (jsonb_typeof(theme) = 'object'),
  ADD COLUMN theme_css TEXT NOT NULL DEFAULT '' CHECK (OCTET_LENGTH(theme_css) <= 20000);

UPDATE projects SET theme = jsonb_build_object(
    'mode', checkout_theme,
    'light', jsonb_build_object('page', '#f5f5f4', 'card', '#ffffff', 'text', '#0a0a0a', 'accent', COALESCE(accent_color, '#0a0a0a')),
    'dark', jsonb_build_object('page', '#080808', 'card', '#111111', 'text', '#f4f4f4', 'accent', COALESCE(accent_color, '#f4f4f4')))
  WHERE accent_color IS NOT NULL OR checkout_theme <> 'auto';

ALTER TABLE projects DROP COLUMN accent_color, DROP COLUMN checkout_theme;
