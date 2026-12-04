-- Données de départ, identiques à celles du mode en mémoire (voir main.rs).
-- ON CONFLICT : sans effet si elles existent déjà.

INSERT INTO users (id, name, role) VALUES
    ('A-001',    'Alice',       'applicant'),
    ('A-002',    'Bob',         'applicant'),
    ('RESP-001', 'Responsable', 'responsible')
ON CONFLICT (id) DO NOTHING;

INSERT INTO rooms (id, name, capacity, kind, is_free) VALUES
    ('R-101', 'Salle 101', 30,  'standard', TRUE),
    ('R-102', 'Salle 102', 20,  'standard', TRUE),
    ('R-001', 'Amphi A',   100, 'amphi',    TRUE)
ON CONFLICT (id) DO NOTHING;
