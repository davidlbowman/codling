// needs: diesel
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection as Db;

diesel::table! { //?
    tickets (id) {
        id -> Integer,
        title -> Text,
        closed -> Bool,
    }
}

#[derive(Queryable)] //?
pub struct Ticket {
    pub id: i32,
    pub title: String,
    pub closed: bool,
}

pub fn open_tickets(conn: &mut Db, search: &str) -> QueryResult<Vec<Ticket>> {
    let pattern = format!("%{}%", search.replace('%', ""));
    tickets::table //~
        .filter(tickets::closed.eq(false))
        .filter(tickets::title.like(pattern))
        .order(tickets::id.desc())
        .load(conn)
}

pub fn close(conn: &mut Db, ticket: i32) -> QueryResult<bool> {
    let change = diesel::update(tickets::table.find(ticket)).set(tickets::closed.eq(true)); //?
    change.execute(conn).map(|rows| rows == 1) //~
}
