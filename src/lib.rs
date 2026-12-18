pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

pub fn health_json() -> &'static str {
    "{\"ok\":true,\"agente\":\"ara1475\",\"porta\":14750}"
}
