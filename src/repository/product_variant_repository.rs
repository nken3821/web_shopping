use diesel::{
    BelongingToDsl, ExpressionMethods, MysqlConnection, QueryDsl, QueryResult, RunQueryDsl,
    SelectableHelper,
};

use crate::{
    interface::BaseRepository,
    models::{NewProductVariant, ProductVariant, ProductWithProductVariant, UpdateProductVariant},
    routes::PRODUCT_REPO,
    schema::product_variants::{self, id},
};

pub struct ProductVariantRepository;

impl BaseRepository for ProductVariantRepository {
    type IdType = i32;
    type InsertModel = NewProductVariant;
    type OutputModel = ProductVariant;
    type UpdateModel = UpdateProductVariant;

    fn find_by_id(
        &self,
        model_id: Self::IdType,
        connection: &mut MysqlConnection,
    ) -> QueryResult<Self::OutputModel> {
        product_variants::table
            .find(model_id)
            .select(ProductVariant::as_select())
            .first(connection)
    }

    fn create(
        &self,
        model: Self::InsertModel,
        connection: &mut MysqlConnection,
    ) -> QueryResult<Self::OutputModel> {
        diesel::insert_into(product_variants::table)
            .values(&model)
            .execute(connection)?;

        match self.get_last_insert_id(connection) {
            Ok(result_id) => product_variants::table
                .find(result_id as i32)
                .select(ProductVariant::as_select())
                .first(connection),
            Err(db_error) => {
                println!("Error when LAST_INSERT_ID: {:?}", db_error);
                Err(db_error)
            }
        }
    }

    fn update(
        &self,
        model_id: Self::IdType,
        model: Self::UpdateModel,
        connection: &mut MysqlConnection,
    ) -> QueryResult<usize> {
        diesel::update(product_variants::table.find(model_id))
            .set(&model)
            .execute(connection)
    }

    fn delete(
        &self,
        model_id: Self::IdType,
        connection: &mut MysqlConnection,
    ) -> QueryResult<usize> {
        diesel::delete(product_variants::table.find(model_id)).execute(connection)
    }

    fn delete_more(
        &self,
        list_model_id: Vec<Self::IdType>,
        connection: &mut MysqlConnection,
    ) -> QueryResult<usize> {
        diesel::delete(product_variants::table.filter(id.eq_any(list_model_id))).execute(connection)
    }
}

impl ProductVariantRepository {
    pub fn find_all(
        &self,
        product_id: i32,
        connection: &mut MysqlConnection,
    ) -> QueryResult<ProductWithProductVariant> {
        let product = PRODUCT_REPO.find_by_id(product_id, connection)?;
        let product_product_variants =
            ProductVariant::belonging_to(&product).load::<ProductVariant>(connection)?;

        Ok(ProductWithProductVariant {
            product,
            product_variants: product_product_variants,
        })
    }
    pub fn get_by_variant_id(
        &self,
        variant_id: i32,
        connection: &mut MysqlConnection,
    ) -> QueryResult<ProductVariant> {
        product_variants::table.find(variant_id).first(connection)
    }
}
