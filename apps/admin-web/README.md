# admin-web

## Purpose

Administrasi: dashboard, user accounts and their roles, roles with the permission matrix, the permission catalog, the school profile with its map and social media, reference data (school unit types, religions, blood types), uploaded files and the change history.

## Rules of this app

- `leaflet` belongs to this app only and is used by `SchoolLocationMap.vue`.

## Good to know

- `DELETE /school-unit-types/{id}` needs `school-units.update`, and `GET /permissions` needs `roles.read`.
- `DELETE /files/{id}` can answer `409 FILE_IN_USE` with a list `references`; the page shows where the file is still used.
