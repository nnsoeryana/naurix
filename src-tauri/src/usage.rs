//! Tauri commands for token usage (ADR 0033). The logic is in Core.

use naurix_core::persistence::Db;
use naurix_core::usage::price::Prices;
use naurix_core::usage::query::{Filter, Report};
use naurix_core::usage::store::UsageStore;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub async fn usage_report(
    db: State<'_, Arc<Db>>,
    filter: Filter,
    page: u32,
) -> Result<Report, String> {
    let db = db.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        UsageStore::new(&db)
            .report(&filter, &Prices::load(&db), page)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn usage_prices(db: State<'_, Arc<Db>>) -> Result<Prices, String> {
    Ok(Prices::load(&db))
}

#[tauri::command]
pub async fn usage_prices_save(db: State<'_, Arc<Db>>, prices: Prices) -> Result<Prices, String> {
    prices.save(&db).map_err(|e| e.to_string())?;
    Ok(prices)
}
