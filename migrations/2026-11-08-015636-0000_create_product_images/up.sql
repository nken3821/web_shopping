-- Your SQL goes here
CREATE TABLE product_images (
  id         INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  product_id INT NOT NULL,
  variant_id INT NULL,                -- ảnh riêng của một biến thể (tùy chọn)
  url        VARCHAR(500) NOT NULL,
  alt_text   VARCHAR(255) NULL,
  sort_order INT NOT NULL DEFAULT 0,  -- ảnh có sort_order nhỏ nhất là ảnh đại diện
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  INDEX idx_images_product (product_id, sort_order),
  CONSTRAINT fk_images_product FOREIGN KEY (product_id)
    REFERENCES products(id) ON DELETE CASCADE,
  CONSTRAINT fk_images_variant FOREIGN KEY (variant_id)
    REFERENCES product_variants(id) ON DELETE SET NULL
);
