#![allow(unused_variables, unused_imports)]
mod json;
mod postgres;
mod redis;
mod sqlite;
mod tomls;
mod xml;

use ::std::{
    env::{self, args},
    fs::read_to_string,
};

use toml;

use crate::{
    json::{dynamic::dynamic::load_json_dynamic, statics::statics::load_json_static},
    tomls::{dynamic::dynamic::load_toml_dynamic, statics::statics::load_toml_static},
    xml::xml::load_xml_file,
};
fn main() {
    // load_toml_static();
    // load_toml_dynamic();
    // load_json_dynamic();
    // load_json_static();
    load_xml_file();
}
