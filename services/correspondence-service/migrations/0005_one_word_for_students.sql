UPDATE letter_categories
SET name = replace(name, 'Santri', 'Siswa'),
    description = replace(description, 'santri', 'siswa')
WHERE name LIKE '%Santri%' OR description LIKE '%santri%';

UPDATE letter_templates
SET default_recipient_html = replace(default_recipient_html, 'Wali Santri', 'Wali Siswa'),
    body_html = replace(body_html, 'benar santri aktif', 'benar siswa aktif')
WHERE default_recipient_html LIKE '%Wali Santri%' OR body_html LIKE '%benar santri aktif%';
