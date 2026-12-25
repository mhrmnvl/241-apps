UPDATE accounts SET name = replace(name, 'Santri', 'Siswa') WHERE name LIKE '%Santri%';
UPDATE funds SET name = replace(name, 'Santri', 'Siswa') WHERE name LIKE '%Santri%';
UPDATE transaction_categories SET name = replace(name, 'Santri', 'Siswa') WHERE name LIKE '%Santri%';
UPDATE fee_types SET name = replace(name, 'Santri', 'Siswa') WHERE name LIKE '%Santri%';
UPDATE fee_packages SET description = replace(description, 'buku santri', 'buku siswa') WHERE description LIKE '%buku santri%';
