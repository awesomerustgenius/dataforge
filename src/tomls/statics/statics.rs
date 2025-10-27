#![allow(dead_code)]

use ::serde::Deserialize;
use ::std::{env::args, fs::read_to_string};

#[derive(Deserialize, Debug)]
struct Input {
    json_file: String,
    xml_file: String,
}
#[derive(Deserialize, Debug)]
struct Sqlite {
    db_file: String,
}
#[derive(Deserialize, Debug)]
struct Redis {
    host: String,
}
#[derive(Deserialize, Debug)]
struct Postgresql {
    username: String,
    password: String,
    host: String,
    port: String,
    database: String,
}

#[derive(Deserialize, Debug)]
struct Config {
    input: Input,
    sqlite: Sqlite,
    postgresql: Postgresql,
    redis: Redis,
}

pub fn load_toml_static() {
    let config_value: Config = {
        let config_path = args().nth(1).unwrap();
        let config_text = read_to_string(&config_path).unwrap();
        toml::from_str(&config_text).unwrap()
    };

    println!(
        "[Postgresql].Database: {:#?}",
        config_value.postgresql.database
    );
}
