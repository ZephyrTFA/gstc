use crate::model::dock::DockingEventModel;
use chrono::DateTime;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type PortDataCollation = BTreeMap<String, PortStatistics>;

#[derive(Serialize, Deserialize, Clone)]
pub struct PortStatistics {
    pub name: String,
    safe_count: i64,
    suspicious_count: i64,
    last_updated: NaiveDateTime,
    prior_port_counts: sqlx::types::Json<BTreeMap<String, i64>>,
}

impl PortStatistics {
    pub fn new(name: String) -> Self {
        Self {
            name,
            safe_count: 0,
            suspicious_count: 0,
            last_updated: DateTime::from_timestamp(0, 0).unwrap().naive_local(),
            prior_port_counts: sqlx::types::Json(BTreeMap::new()),
        }
    }
}

#[cfg(feature = "sqlite")]
impl PortStatistics {
    pub async fn handle_docking_event(
        &mut self,
        db: &sqlx::SqlitePool,
        docking_event: &DockingEventModel,
    ) -> anyhow::Result<()> {
        let (safe_count, suspicious_count) =
            if crate::api::is_docking_event_suspicious(docking_event) {
                (1, 0)
            } else {
                (0, 1)
            };
        // fetch latest
        let latest_row = Self::query_from_db(&self.name, db).await?;
        self.safe_count = latest_row.safe_count + safe_count;
        self.suspicious_count = latest_row.suspicious_count + suspicious_count;
        if latest_row.last_updated < docking_event.arrival_time {
            self.last_updated = docking_event.arrival_time;
        }
        for port in &docking_event.previous_ports.0 {
            self.prior_port_counts
                .0
                .entry(port.clone())
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
        self.upsert_into_db(db).await?;
        Ok(())
    }

    pub async fn upsert_into_db(&self, db: &sqlx::SqlitePool) -> anyhow::Result<i64> {
        let prior_port_counts = serde_json::to_string(&self.prior_port_counts)?;
        let row = sqlx::query!(
            r#"
                INSERT INTO ports (name, safe_count, suspicious_count, last_updated, prior_port_counts)
                VALUES ($1, $2, $3, $4, $5)
                ON CONFLICT (name) DO UPDATE SET
                    safe_count = excluded.safe_count,
                    suspicious_count = excluded.suspicious_count,
                    last_updated = excluded.last_updated,
                    prior_port_counts = excluded.prior_port_counts
            "#,
            self.name,
            self.safe_count,
            self.suspicious_count,
            self.last_updated,
            prior_port_counts
        )
        .execute(db)
        .await?;
        Ok(row.last_insert_rowid())
    }

    pub async fn query_from_db(port_name: &str, db: &sqlx::SqlitePool) -> anyhow::Result<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"
                SELECT name, safe_count, suspicious_count, last_updated,
                    prior_port_counts as "prior_port_counts: sqlx::types::Json<BTreeMap<String, i64>>"
                FROM ports WHERE name = $1
            "#,
            port_name
        )
        .fetch_optional(db)
        .await?;
        Ok(row.unwrap_or_else(|| Self::new(port_name.to_string())))
    }

    pub async fn query_from_db_all(db: &sqlx::SqlitePool) -> anyhow::Result<Vec<Self>> {
        Ok(sqlx::query_as!(
            PortStatistics,
            r#"
                SELECT name, safe_count, suspicious_count, last_updated,
                    prior_port_counts as "prior_port_counts: sqlx::types::Json<BTreeMap<String, i64>>"
                FROM ports
            "#
        )
        .fetch_all(db)
        .await?.into_iter().collect())
    }
}
