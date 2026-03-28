use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize)]
pub struct DockingEventModel {
    pub id: i64,
    pub ship_id: String,
    pub port_id: String,
    pub cargo_manifest: sqlx::types::Json<BTreeSet<String>>,
    pub crew_count: i64,
    pub arrival_time: NaiveDateTime,
    pub previous_ports: sqlx::types::Json<BTreeSet<String>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DockingEventApi {
    pub ship_id: String,
    pub port_id: String,
    pub cargo_manifest: BTreeSet<String>,
    pub crew_count: i64,
    pub arrival_time: NaiveDateTime,
    pub previous_ports: BTreeSet<String>,
}

#[cfg(feature = "sqlite")]
impl DockingEventApi {
    pub async fn insert_into_db(&self, db: &sqlx::SqlitePool) -> anyhow::Result<DockingEventModel> {
        let cargo_manifest = serde_json::to_string(&self.cargo_manifest)?;
        let previous_ports = serde_json::to_string(&self.previous_ports)?;
        let row = sqlx::query!( 
            "INSERT INTO docking_events (ship_id, port_id, cargo_manifest, crew_count, arrival_time, previous_ports) VALUES ($1, $2, $3, $4, $5, $6)",
            self.ship_id,
            self.port_id,
            cargo_manifest,
            self.crew_count,
            self.arrival_time,
            previous_ports
        )
        .execute(db)
        .await?;
        Ok(DockingEventModel {
            id: row.last_insert_rowid(),
            ship_id: self.ship_id.clone(),
            port_id: self.port_id.clone(),
            cargo_manifest: sqlx::types::Json(self.cargo_manifest.clone()),
            crew_count: self.crew_count,
            arrival_time: self.arrival_time,
            previous_ports: sqlx::types::Json(self.previous_ports.clone()),
        })
    }
}

impl From<DockingEventModel> for DockingEventApi {
    fn from(event: DockingEventModel) -> Self {
        Self {
            ship_id: event.ship_id,
            port_id: event.port_id,
            cargo_manifest: event.cargo_manifest.0,
            crew_count: event.crew_count,
            arrival_time: event.arrival_time,
            previous_ports: event.previous_ports.0,
        }
    }
}

#[cfg(feature = "sqlite")]
impl DockingEventModel {
    pub async fn insert_into_db(&self, db: &sqlx::SqlitePool) -> anyhow::Result<i64> {
        let cargo_manifest = serde_json::to_string(&self.cargo_manifest)?;
        let previous_ports = serde_json::to_string(&self.previous_ports)?;
        let row = sqlx::query!( 
            "INSERT INTO docking_events (ship_id, port_id, cargo_manifest, crew_count, arrival_time, previous_ports) VALUES ($1, $2, $3, $4, $5, $6)",
            self.ship_id,
            self.port_id,
            cargo_manifest,
            self.crew_count,
            self.arrival_time,
            previous_ports
        )
        .execute(db)
        .await?;
        Ok(row.last_insert_rowid())
    }

    pub async fn query_from_db(
        docking_event_id: i64,
        db: &sqlx::SqlitePool,
    ) -> anyhow::Result<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"
                SELECT id, ship_id, port_id, crew_count, arrival_time,
                    previous_ports as "previous_ports: sqlx::types::Json<BTreeSet<String>>",
                    cargo_manifest as "cargo_manifest: sqlx::types::Json<BTreeSet<String>>"
                FROM docking_events WHERE id = $1"#,
            docking_event_id
        )
        .fetch_one(db)
        .await?;
        Ok(row)
    }
}
