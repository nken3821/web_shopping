use diesel::{
    BelongingToDsl, ExpressionMethods, MysqlConnection, QueryDsl, QueryResult, RunQueryDsl,
    SelectableHelper,
};

use crate::{
    interface::BaseRepository,
    models::{CaterogyWithProduct, NewProduct, Product, UpdateProduct},
    routes::CATEROGY_REPO,
    schema::products::{self, id},
};

pub struct ProductRepository;

impl BaseRepository for ProductRepository {
    type IdType = i32;
    type InsertModel = NewProduct;
    type OutputModel = Product;
    type UpdateModel = UpdateProduct;

    fn find_by_id(
        &self,
        model_id: Self::IdType,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> diesel::prelude::QueryResult<Self::OutputModel> {
        products::table
            .find(model_id)
            .select(Product::as_select())
            .first(connection)
    }

    fn create(
        &self,
        model: Self::InsertModel,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> diesel::prelude::QueryResult<Self::OutputModel> {
        diesel::insert_into(products::table)
            .values(&model)
            .execute(connection)?;

        match self.get_last_insert_id(connection) {
            Ok(result_id) => products::table
                .find(result_id as i32)
                .select(Product::as_select())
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
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> diesel::prelude::QueryResult<usize> {
        diesel::update(products::table.find(model_id))
            .set(&model)
            .execute(connection)
    }

    fn delete(
        &self,
        model_id: Self::IdType,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> diesel::prelude::QueryResult<usize> {
        diesel::delete(products::table.find(model_id)).execute(connection)
    }

    fn delete_more(
        &self,
        list_model_id: Vec<Self::IdType>,
        connection: &mut diesel::prelude::MysqlConnection,
    ) -> diesel::prelude::QueryResult<usize> {
        diesel::delete(products::table.filter(id.eq_any(list_model_id))).execute(connection)
    }
}

impl ProductRepository {
    pub fn find_all(
        &self,
        caterogy_id: i32,
        connection: &mut MysqlConnection,
    ) -> QueryResult<CaterogyWithProduct> {
        let caterogy = CATEROGY_REPO.find_by_id(caterogy_id, connection)?;
        let caterogy_products = Product::belonging_to(&caterogy).load::<Product>(connection)?;

        Ok(CaterogyWithProduct {
            caterogy,
            products: caterogy_products,
        })
    }
}
