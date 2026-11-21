-- VanCan Database Schema
-- Simulation Only (is_simulated=true on every row)

CREATE TABLE canners (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    phone TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE drivers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    is_active BOOLEAN DEFAULT TRUE,
    lat REAL NOT NULL,
    lng REAL NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE lots (
    id INTEGER PRIMARY KEY,
    canner_id INTEGER NOT NULL,
    status TEXT NOT NULL, -- LOT_POSTED, DRIVER_ASSIGNED, PICKED_UP, DEPOT_RECEIPT_ENTERED, PAYOUT_SPLIT, PAYOUT_PAID
    estimated_count INTEGER NOT NULL,
    pickup_window TEXT NOT NULL, -- morning, afternoon, evening
    lat REAL NOT NULL,
    lng REAL NOT NULL,
    is_simulated BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (canner_id) REFERENCES canners(id)
);

CREATE TABLE assignments (
    id INTEGER PRIMARY KEY,
    lot_id INTEGER NOT NULL UNIQUE,
    driver_id INTEGER NOT NULL,
    input_hash INTEGER NOT NULL,
    output_hash INTEGER NOT NULL,
    assigned_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (lot_id) REFERENCES lots(id),
    FOREIGN KEY (driver_id) REFERENCES drivers(id)
);

CREATE TABLE depot_receipts (
    id INTEGER PRIMARY KEY,
    lot_id INTEGER NOT NULL UNIQUE,
    depot_count INTEGER NOT NULL,
    rejected_count INTEGER NOT NULL,
    total_redeemed_cents INTEGER NOT NULL,
    is_simulated BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (lot_id) REFERENCES lots(id)
);

CREATE TABLE payouts (
    id INTEGER PRIMARY KEY,
    lot_id INTEGER NOT NULL UNIQUE,
    total_cents INTEGER NOT NULL,
    canner_cents INTEGER NOT NULL,
    driver_cents INTEGER NOT NULL,
    vancan_cents INTEGER NOT NULL,
    status TEXT NOT NULL, -- PENDING, PAID, REVIEW
    is_simulated BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (lot_id) REFERENCES lots(id)
);

CREATE TABLE events (
    id INTEGER PRIMARY KEY,
    lot_id INTEGER NOT NULL,
    event_type TEXT NOT NULL, -- LOT_POSTED, DRIVER_ASSIGNED, PICKED_UP, DEPOT_RECEIPT_ENTERED, PAYOUT_SPLIT, PAYOUT_PAID
    payload_json TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (lot_id) REFERENCES lots(id)
);
