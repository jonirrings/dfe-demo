-- DFE Demo: shopping cart schema + seed data

CREATE TABLE IF NOT EXISTS products (
    id      TEXT PRIMARY KEY,
    name    TEXT NOT NULL,
    price   REAL NOT NULL,
    stock   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS cart_items (
    cart_id      TEXT NOT NULL,
    product_id   TEXT NOT NULL,
    product_name TEXT NOT NULL,
    quantity     INTEGER NOT NULL,
    unit_price   REAL NOT NULL,
    PRIMARY KEY (cart_id, product_id)
);

INSERT OR IGNORE INTO products (id, name, price, stock) VALUES
    ('p001', 'Mechanical Keyboard', 89.99, 50),
    ('p002', 'Wireless Mouse',      29.99, 200),
    ('p003', 'USB-C Hub',            45.00, 0);
