use diesel::{
    ExpressionMethods, MysqlConnection, QueryDsl, QueryResult, RunQueryDsl, SelectableHelper,
};

use crate::{
    interface::BaseRepository,
    models::{Category, NewCategory, UpdateCategory},
    schema::categories::{self, id},
};

pub struct CategoryRepository;

impl BaseRepository for CategoryRepository {
    type IdType = i32;
    type InsertModel = NewCategory;
    type OutputModel = Category;
    type UpdateModel = UpdateCategory;

    fn find_by_id(
        &self,
        model_id: i32,
        connection: &mut MysqlConnection,
    ) -> diesel::prelude::QueryResult<Category> {
        categories::table
            .find(model_id)
            .select(Category::as_select())
            .first(connection)
    }

    fn create(
        &self,
        model: Self::InsertModel,
        connection: &mut MysqlConnection,
    ) -> QueryResult<Category> {
        diesel::insert_into(categories::table)
            .values(&model)
            .execute(connection)?;

        match self.get_last_insert_id(connection) {
            Ok(result_id) => categories::table
                .find(result_id as i32)
                .select(Category::as_select())
                .first(connection),
            Err(db_error) => {
                println!("Error when LAST_INSERT_ID: {:?}", db_error);
                Err(db_error)
            }
        }
    }

    fn update(
        &self,
        model_id: i32,
        model: Self::UpdateModel,
        connection: &mut MysqlConnection,
    ) -> QueryResult<usize> {
        diesel::update(categories::table.find(model_id))
            .set(&model)
            .execute(connection)
    }

    fn delete(&self, model_id: i32, connection: &mut MysqlConnection) -> QueryResult<usize> {
        diesel::delete(categories::table.find(model_id)).execute(connection)
    }

    fn delete_more(
        &self,
        list_model_id: Vec<Self::IdType>,
        connection: &mut MysqlConnection,
    ) -> QueryResult<usize> {
        diesel::delete(categories::table.filter(id.eq_any(list_model_id))).execute(connection)
    }
}

impl CategoryRepository {
    pub fn find_all(&self, connection: &mut MysqlConnection) -> QueryResult<Vec<Category>> {
        categories::table
            .select(Category::as_select())
            .load(connection)
    }
}
