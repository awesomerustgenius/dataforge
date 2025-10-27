#![allow(dead_code)]
use ::std::{
    env::args,
    fs::{read_to_string, write},
};

use ::serde_json::{Number, Value};

pub fn load_json_dynamic() {
    // Get the filenames from the command line.
    let input_path = args().nth(1).unwrap();
    let output_path = args().nth(2).unwrap();
    let mut sales = {
        // Load the input file .nth(1) into a String.
        let sales_string = read_to_string(&input_path).unwrap();
        // Parse the string into a dynamically typed json structure.
        serde_json::from_str::<Value>(&sales_string).unwrap()
    };
    //Get the field of the structure containing the quantity of sold oranges
    if let Value::Number(num) = &sales["sales"][1]["quantity"] {
        // Increment the quantity and mutate the original
        sales["sales"][1]["quantity"] =
            Value::Number(Number::from_f64(num.as_f64().unwrap() + 1.5).unwrap())
    }
    // Save the json structure  into another file.
    write(output_path, serde_json::to_string_pretty(&sales).unwrap()).unwrap();
}
