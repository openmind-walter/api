// extern crate walter_util;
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
    pub redis_url: String,
    pub client_origins: String,

    pub access_token_private_key: String,
    pub access_token_public_key: String,
    pub access_token_expires_in: String,
    pub access_token_max_age: i64,

    pub refresh_token_private_key: String,
    pub refresh_token_public_key: String,
    pub refresh_token_expires_in: String,
    pub refresh_token_max_age: i64,
    pub global_map: GlobalMap,
    // pub git_repo: String,
    // pub git_resource: String
}

impl Config {
    pub fn init() -> Config {
        let database_url = get_env_var("POSTGRES_URL");
        let redis_url = get_env_var("REDIS_URL");
        let client_origins = get_env_var("CLIENT_ORIGINS");

        let access_token_private_key = get_env_var("ACCESS_TOKEN_PRIVATE_KEY");
        let access_token_public_key = get_env_var("ACCESS_TOKEN_PUBLIC_KEY");
        let access_token_expires_in = get_env_var("ACCESS_TOKEN_EXPIRED_IN");
        let access_token_max_age = get_env_var("ACCESS_TOKEN_MAXAGE");

        let refresh_token_private_key = get_env_var("REFRESH_TOKEN_PRIVATE_KEY");
        let refresh_token_public_key = get_env_var("REFRESH_TOKEN_PUBLIC_KEY");
        let refresh_token_expires_in = get_env_var("REFRESH_TOKEN_EXPIRED_IN");
        let refresh_token_max_age = get_env_var("REFRESH_TOKEN_MAXAGE");
        // let git_repo = get_env_var("GIT_REPO");
        // let git_resource = get_env_var("GIT_RESOURCE");
        // let git_output = get_env_var("PGSQL_DEF_PROPERTIES");
        // let o = git_download::repo(&git_repo)
        //     .branch_name("main")
        //     .add_file(&git_resource, &git_output).exec();
        // println!("Git Download {:?} {:?}", git_output, o);
        let global_map: GlobalMap = load_properties(&get_env_var("PGSQL_DEF_PROPERTIES"));

        // println!("{:?} {:?} {:?}", &git_resource, &git_output, global_map);
        //load_properties("PgSQLdef.properties");

        let server_port = get_env_var("SERVER_PORT");

        Config {
            server_port,
            database_url,
            redis_url,
            client_origins,
            access_token_private_key,
            access_token_public_key,
            refresh_token_private_key,
            refresh_token_public_key,
            access_token_expires_in,
            refresh_token_expires_in,
            access_token_max_age: access_token_max_age.parse::<i64>().unwrap(),
            refresh_token_max_age: refresh_token_max_age.parse::<i64>().unwrap(),
            global_map,
            // git_repo,
            // git_resource
        }
    }
}
