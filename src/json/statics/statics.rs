#![allow(dead_code)]
use ::std::{
    env::args,
    fs::{read_to_string, write},
};

use serde_derive::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
struct Products {
    id: i32,
    category: String,
    name: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct Sales {
    id: String,
    product_id: i32,
    date: i32,
    quantity: f64,
    unit: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct SalesAndProducts {
    products: Vec<Products>,
    sales: Vec<Sales>,
}

pub fn load_json_static() {
    let input_path = args().nth(1).unwrap();
    let output_path = args().nth(2).unwrap();

    let mut sales_and_products = {
        let json_content = read_to_string(&input_path).unwrap();
        // Load the sale structure from the string.
        serde_json::from_str::<SalesAndProducts>(&json_content).unwrap()
    };

    // increase the weight of sold oranges.
    sales_and_products.sales[1].quantity += 1.5;
    write(
        output_path,
        serde_json::to_string_pretty(&sales_and_products).unwrap(),
    )
    .unwrap();
}
