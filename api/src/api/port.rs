use crate::{
    database::Database,
    model::{
        ApiResponse,
        dock::DockingEventApi,
        port::{PortDataCollation, PortStatistics},
    },
};
use actix_web::{
    get,
    http::StatusCode,
    post,
    web::{self, ThinData},
};
#[cfg(feature = "sqlite")]
use sqlx::Sqlite;
use std::sync::Arc;
use tokio::sync::RwLock;

#[get("/port/{port_name}")]
pub async fn get_port_statistics(
    port_name: web::Path<String>,
    port_data: ThinData<Arc<RwLock<PortDataCollation>>>,
) -> ApiResponse<PortStatistics> {
    let port_name = port_name.into_inner();
    let port_data = port_data.read().await;
    let port = port_data.get(&port_name);
    if port.is_none() {
        return ApiResponse::error(
            format!("Port {} does not exist", port_name),
            StatusCode::NOT_FOUND,
        );
    }
    let port = port.unwrap();
    ApiResponse::ok(port.clone())
}

#[get("/port")]
pub async fn get_all_ports(
    data: ThinData<Arc<RwLock<PortDataCollation>>>,
) -> ApiResponse<PortDataCollation> {
    let data = data.read().await;
    ApiResponse::ok(data.clone())
}

#[post("/docking_event")]
pub async fn handle_docking_event(
    port_data: ThinData<Arc<RwLock<PortDataCollation>>>,
    database: ThinData<Database<Sqlite>>,
    event: actix_web::web::Json<DockingEventApi>,
) -> ApiResponse<()> {
    if let Err(e) = database
        .handle_docking_event(&event.0, port_data.write().await)
        .await
    {
        return ApiResponse::error_inner(
            "failed to insert docking event",
            e,
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    ApiResponse::ok(())
}
