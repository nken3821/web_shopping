use serde::{Deserialize, Serialize};

use crate::enums::Model::{CART, PRODUCTVARIANT};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub enum Model {
    ADDRESS,
    USER,
    CATEROGY,
    PRODUCT,
    PRODUCTVARIANT,
    CART,
}

impl Model {
    pub fn as_str(&self) -> &'static str {
        match self {
            Model::ADDRESS => "address",
            Model::USER => "user",
            Model::CATEROGY => "caterogy",
            Model::PRODUCT => "product",
            Model::PRODUCTVARIANT => "product_variant",
            Model::CART => "cart",
        }
    }
}

impl TryFrom<&str> for Model {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "address" => Ok(Model::ADDRESS),
            "user" => Ok(Model::USER),
            "caterogy" => Ok(Model::CATEROGY),
            "product" => Ok(Model::PRODUCT),
            "product_variant" => Ok(PRODUCTVARIANT),
            "cart" => Ok(CART),
            _ => Err(format!("Invalid model: {value}")),
        }
    }
}
