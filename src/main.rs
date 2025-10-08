use axum:: {
    http::StatusCode, routing::{get, post}, Router, response::{IntoResponse, Response}
};
use sqlx::{
    postgres::{PgPoolOptions, PgQueryResult}, Executor, Pool, Postgres
};
use serde::{Serialize, Deserialize};
use axum::extract::{Path, Query, Json};
#[derive(Serialize, Deserialize, Debug)]
struct User{
    username: String,
    email: String,
    password: String,
    name: String,
    fund: i32,
    deleted: bool
}

#[tokio::main]
async fn main()->std::io::Result<()>{
    let app = Router::new().route("/", get(hello_world)).route("/post",post(post_data));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    Ok(())
}

async fn hello_world()->String{
    let hello = String::from("Hello World");
    hello
}

//add Result<Response, StatusCode> later on 
async fn post_data(Json(payload): Json<User>){
    //connect to db using sqlx 
    // let pool: sqlx::Pool<sqlx::Postgres> = PgPoolOptions::new().max_connections(5).connect("postgresql://postgres:omkarpanda88@localhost:5432/postgres").await?;
    let pool = connect_to_db().await.expect("Did not recieve the db connection pool");
    let reply_1 = enter_values().await;
    let reply_2 = pool.execute("SELECT * FROM \"Users_rs\"; ").await.expect("Did not work");
    println!("{:?}",reply_1);
}

async fn connect_to_db()->Option<Pool<Postgres>>{
    let pool = PgPoolOptions::new().max_connections(5).connect("postgresql://postgres:omkarpanda88@localhost:5432/postgres").await;
    match pool {
        Ok(pool)=>Some(pool),
        Err(_e)=>None
    }
}

// async fn create_tables()->PgQueryResult{
//     let pool = connect_to_db().await.expect("Did not recieve the db connection pool");
//     let query = "
//         CREATE TABLE \"public\".\"Users_rs\" (
//     \"id\" SERIAL NOT NULL,
//     \"email\" TEXT NOT NULL,
//     \"username\" TEXT NOT NULL,
//     \"password\" TEXT NOT NULL,
//     \"name\" TEXT NOT NULL,
//     \"fund\" DECIMAL(10,2) NOT NULL,
//     \"deleted\" BOOLEAN NOT NULL,

//     CONSTRAINT \"Users_rs_pkey\" PRIMARY KEY (\"id\")
// );
//     ";
//     let result = pool.execute(query).await.expect("The query could not run");
//     result
// }

async fn enter_values()->PgQueryResult{
    let pool = connect_to_db().await.expect("Did not recieve the DB connection pool");
    let query = "SELECT * FROM \"Users_rs\"";
    let result = pool.execute(query).await.expect("The query could not run");
    result 
}