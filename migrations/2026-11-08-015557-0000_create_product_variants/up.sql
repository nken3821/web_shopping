-- Your SQL goes here
CREATE TABLE product_variants (
  id               INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  product_id       INT NOT NULL,
  sku              VARCHAR(64) NOT NULL,
  name             VARCHAR(150) NULL,       -- "Đen / M"
  price            BIGINT NOT NULL,         -- VND, không dùng số thực
  compare_at_price BIGINT NULL,             -- giá gốc (gạch ngang), nếu có
  stock_quantity   INT NOT NULL DEFAULT 0,
  attributes       JSON NULL,               -- {"color":"đen","size":"M"}
  is_active        BOOLEAN NOT NULL DEFAULT TRUE,
  created_at       DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at       DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uq_variants_sku (sku),
  INDEX idx_variants_product (product_id),
  CONSTRAINT chk_variants_price CHECK (price >= 0),
  CONSTRAINT chk_variants_stock CHECK (stock_quantity >= 0),
  CONSTRAINT fk_variants_product FOREIGN KEY (product_id)
    REFERENCES products(id) ON DELETE CASCADE
);
