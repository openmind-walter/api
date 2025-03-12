use std::collections::HashSet;

use indexmap::IndexMap;
use walter_util::load_properties;

fn get_env_var(var_name: &str) -> String {
    //    std::env::var(var_name).unwrap_or_else(|_| panic!("{} must be set", var_name))
    println!("{}", var_name);
    std::env::var(var_name).expect("variable not set")
}

type GlobalMap = IndexMap<String, String>;

#[derive(Debug, Clone)]
pub struct Config {
    pub server_port: String,
    pub database_url: String,
    pub database_url_ro: String,
    pub auth_service_url: String,
    pub global_map: GlobalMap,
    pub global_set: HashSet<String>,
    pub allowed_origins: String,
}

impl Config {
    pub fn init() -> Config {
        let server_port = get_env_var("SERVER_PORT");
        let database_url = get_env_var("POSTGRES_URL");
        let database_url_ro: String = std::env::var("POSTGRES_URL_READONLY").unwrap_or_default();

        let auth_service_url = get_env_var("AUTH_REDIS_SERVICE_URL");
        let conf_map: GlobalMap = load_properties(&get_env_var("PGSQL_DEF_PROPERTIES"));


        let global_map: GlobalMap = conf_map.iter()
        .map(|(key, value)| {
            let new_key = if key.starts_with('_') {
                key.trim_start_matches('_').to_string() // Remove "_" prefix
            } else {
                key.clone() // Keep unchanged
            };
            (new_key, value.clone()) // Store in new map
        })
        .collect();

        let allowed_origins: String = get_env_var("ALLOWED_ORIGINS");

        let global_set = conf_map.iter()
            .filter(|(key, _)| key.starts_with('_')) // Filter keys starting with "_"
            .map(|(key, _)| key.trim_start_matches('_').to_string().to_lowercase()) // Remove "_" before storing            
            .collect();

        Config {
            server_port,
            database_url,
            database_url_ro,
            auth_service_url,
            global_map,
            global_set,
            allowed_origins,
        }
    }
}
