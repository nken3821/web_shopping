-- Your SQL goes here
CREATE TABLE products (
  id          INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  category_id INT NOT NULL,
  name        VARCHAR(255) NOT NULL,
  slug        VARCHAR(280) NOT NULL,
  description TEXT NULL,
  brand       VARCHAR(100) NULL,
  status      VARCHAR(20) NOT NULL DEFAULT 'draft',  -- draft | active | hidden
  created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  deleted_at  DATETIME NULL,
  UNIQUE KEY uq_products_slug (slug),
  INDEX idx_products_category (category_id),
  INDEX idx_products_status (status),
  FULLTEXT KEY ft_products_name (name),
  CONSTRAINT fk_products_category FOREIGN KEY (category_id)
    REFERENCES categories(id)
);
