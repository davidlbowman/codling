// needs: sea-orm
use sea_orm::entity::prelude::*;
use sea_orm::{ActiveValue::Set, Database, DatabaseConnection};

pub mod part {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)] //?
    #[sea_orm(table_name = "part")] //?
    pub struct Model {
        #[sea_orm(primary_key)] //?
        pub id: i32,
        pub shelf: String,
        pub amount: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)] //?
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub async fn warehouse(url: String) -> Result<DatabaseConnection, DbErr> {
    Database::connect(url).await //~
}

pub async fn shelf(db: &DatabaseConnection, name: &str) -> Result<Vec<part::Model>, DbErr> {
    part::Entity::find().filter(part::Column::Shelf.eq(name)).all(db).await //~
}

pub async fn take(db: &DatabaseConnection, found: part::Model) -> Result<i32, DbErr> {
    let left = (found.amount - 1).max(0);
    let mut active: part::ActiveModel = found.into();
    active.amount = Set(left);
    active.update(db).await.map(|saved| saved.amount) //~
}
