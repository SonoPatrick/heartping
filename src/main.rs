



/*struct HPing {
    from:str,
    to:str,
    tipo:int
}*/

use axum::{
    routing::get,
    Router,
};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "Hello, World!" }));
    let paginaprova:Router = Router::new() 
    .route("/", get(|| async {"grande pat"}) )
    .route("/provamultipla", get(|| async {"testiamml"}));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
     let listene1r = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
     tokio::join!(
    async {axum::serve(listener, app).await.unwrap() },
    async {   axum::serve(listene1r, paginaprova).await.unwrap()},
     );
}