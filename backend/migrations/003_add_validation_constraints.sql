-- Add validation constraints to prevent invalid data

-- Quantity must be positive
ALTER TABLE harvests 
    ADD CONSTRAINT check_harvest_quantity_positive 
    CHECK (quantity > 0);

ALTER TABLE sales 
    ADD CONSTRAINT check_sale_quantity_positive 
    CHECK (quantity > 0);

ALTER TABLE purchase_requests 
    ADD CONSTRAINT check_purchase_request_quantity_positive 
    CHECK (quantity > 0);

-- Price must be positive
ALTER TABLE sales 
    ADD CONSTRAINT check_sale_price_positive 
    CHECK (price_per_unit > 0);

ALTER TABLE purchase_requests 
    ADD CONSTRAINT check_purchase_request_price_positive 
    CHECK (requested_price_per_unit IS NULL OR requested_price_per_unit > 0);

-- Payment amount must be positive
ALTER TABLE payments 
    ADD CONSTRAINT check_payment_amount_positive 
    CHECK (amount > 0);

-- Distance must be positive if provided
ALTER TABLE deliveries 
    ADD CONSTRAINT check_delivery_distance_positive 
    CHECK (distance_km IS NULL OR distance_km > 0);

-- Duration must be positive if provided
ALTER TABLE deliveries 
    ADD CONSTRAINT check_delivery_duration_positive 
    CHECK (estimated_duration_minutes IS NULL OR estimated_duration_minutes > 0);

