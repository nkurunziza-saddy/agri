-- Purchase requests table - buyers can request crops from co-ops
CREATE TABLE purchase_requests (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    buyer_id UUID NOT NULL,
    coop_id UUID NOT NULL,
    crop_id UUID NOT NULL,
    quantity DECIMAL(10, 2) NOT NULL,
    requested_price_per_unit DECIMAL(10, 2),
    delivery_location VARCHAR(255),
    delivery_date DATE,
    status VARCHAR(50) NOT NULL DEFAULT 'pending', -- pending, accepted, rejected, completed
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_purchase_requests_buyer FOREIGN KEY (buyer_id) REFERENCES users(id) ON DELETE CASCADE,
    CONSTRAINT fk_purchase_requests_coop FOREIGN KEY (coop_id) REFERENCES cooperatives(id) ON DELETE CASCADE,
    CONSTRAINT fk_purchase_requests_crop FOREIGN KEY (crop_id) REFERENCES crops(id) ON DELETE RESTRICT
);

-- Deliveries table - track delivery assignments and status
CREATE TABLE deliveries (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    purchase_request_id UUID,
    sale_id UUID,
    coop_id UUID NOT NULL,
    buyer_id UUID NOT NULL,
    delivery_location VARCHAR(255) NOT NULL,
    delivery_date DATE NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'pending', -- pending, assigned, in_transit, delivered, cancelled
    assigned_to UUID, -- farmer or driver assigned
    distance_km DECIMAL(10, 2),
    estimated_duration_minutes INTEGER,
    actual_delivery_time TIMESTAMPTZ,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_deliveries_purchase_request FOREIGN KEY (purchase_request_id) REFERENCES purchase_requests(id) ON DELETE SET NULL,
    CONSTRAINT fk_deliveries_sale FOREIGN KEY (sale_id) REFERENCES sales(id) ON DELETE SET NULL,
    CONSTRAINT fk_deliveries_coop FOREIGN KEY (coop_id) REFERENCES cooperatives(id) ON DELETE CASCADE,
    CONSTRAINT fk_deliveries_buyer FOREIGN KEY (buyer_id) REFERENCES users(id) ON DELETE CASCADE,
    CHECK (status IN ('pending', 'assigned', 'in_transit', 'delivered', 'cancelled'))
);

-- Indexes for better query performance
CREATE INDEX idx_purchase_requests_buyer_id ON purchase_requests(buyer_id);
CREATE INDEX idx_purchase_requests_coop_id ON purchase_requests(coop_id);
CREATE INDEX idx_purchase_requests_status ON purchase_requests(status);
CREATE INDEX idx_deliveries_coop_id ON deliveries(coop_id);
CREATE INDEX idx_deliveries_buyer_id ON deliveries(buyer_id);
CREATE INDEX idx_deliveries_status ON deliveries(status);
CREATE INDEX idx_deliveries_sale_id ON deliveries(sale_id);

-- Create triggers for updated_at
CREATE TRIGGER update_purchase_requests_updated_at BEFORE UPDATE ON purchase_requests
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_deliveries_updated_at BEFORE UPDATE ON deliveries
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

