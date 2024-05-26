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
    pub auth_service_url: String,
    pub global_map: GlobalMap,
    pub allowed_origins: String,
}

impl Config {
    pub fn init() -> Config {
        let server_port = get_env_var("SERVER_PORT");
        let database_url = get_env_var("POSTGRES_URL");

        let auth_service_url = get_env_var("AUTH_REDIS_SERVICE_URL");
        let global_map: GlobalMap = load_properties(&get_env_var("PGSQL_DEF_PROPERTIES"));

        let allowed_origins: String = get_env_var("ALLOWED_ORIGINS");

        Config {
            server_port,
            database_url,
            auth_service_url,
            global_map,
            allowed_origins,
        }
    }
}
