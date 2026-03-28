pub mod api;
pub mod database;
pub mod model;

use crate::{database::Database, model::port::PortDataCollation};
use actix_web::{App, HttpServer, web::ThinData};
use std::sync::Arc;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenv::dotenv().ok();
    env_logger::try_init().ok();
    let database = Database::new().await?;
    let port_data_collation = Arc::new(RwLock::new(database.rebuild_port_data_collation().await?));
    HttpServer::new(move || {
        App::new()
            .app_data(ThinData::<Arc<RwLock<PortDataCollation>>>(Arc::clone(
                &port_data_collation,
            )))
            .app_data(ThinData(database.clone()))
            .service(crate::api::port::get_port_statistics)
            .service(crate::api::port::get_all_ports)
            .service(crate::api::port::handle_docking_event)
    })
    .bind(("127.0.0.1", 8811))?
    .run()
    .await?;
    Ok(())
}
