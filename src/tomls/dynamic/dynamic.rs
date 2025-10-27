#![allow(unused_imports, unused_variables, dead_code)]
use ::std::env::args;
use std::fs::read_to_string;
use toml;

pub fn load_toml_dynamic() {
    let config_values = {
        let config_path = args().nth(1).unwrap();
        let config_content = read_to_string(&config_path).unwrap();
        // TODO: solve this error.
        config_content.parse::<toml::Value>()
    };

    println!("{:#?}", config_values);
    // println!(
    //     "Toml: dynamic::..[Postgresql].Database: {}",
    //     config_values
    //         .get("postgresql")
    //         .unwrap()
    //         .get("database")
    //         .unwrap()
    //         .as_str()
    //         .unwrap()
    // )
}
