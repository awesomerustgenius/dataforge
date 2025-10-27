#![allow(
    dead_code,
    unused_variables,
    unused_imports,
    unused_mut,
    unused_assignments
)]
use ::std::{env::args, fs::File, io::BufReader};

use ::xml::reader::XmlEvent;
use xml::EventReader;

#[derive(Debug, Default)]
struct Product {
    name: String,
    id: u32,
    category: String,
}

#[derive(Debug, Default)]
struct Sales {
    id: String,
    product_id: u32,
    date: i64,
    quantity: f64,
    unit: String,
}

enum LocationItem {
    Other,
    InSales,
    InProduct,
}

enum LocationProduct {
    InName,
    InId,
    InCategory,
    Other,
}

enum LocationSales {
    Other,
    InId,
    InDate,
    InQuantity,
    InUnit,
    InProductId,
}

pub fn load_xml_file() {
    //
    let mut location_item = LocationItem::Other;
    let mut location_product = LocationProduct::Other;
    let mut location_sales = LocationSales::Other;
    //
    let mut product = Product::default();
    let mut sales = Sales::default();
    //
    let xml_path = args().nth(1).unwrap();
    let xml_file = File::open(xml_path).unwrap();
    let reader = EventReader::new(BufReader::new(xml_file));
    //
    for read in reader {
        let parser = read.unwrap();
        match &location_item {
            //
            LocationItem::Other => match &parser {
                XmlEvent::StartElement { name, .. } if name.local_name == "product" => {
                    location_item = LocationItem::InProduct;
                    location_product = LocationProduct::Other;
                    product = Product::default();
                }
                XmlEvent::StartElement { name, .. } if name.local_name == "sales" => {
                    location_item = LocationItem::InSales;
                    location_sales = LocationSales::Other;
                    sales = Sales::default();
                }
                _ => {}
            },
            //
            LocationItem::InProduct => match &location_product {
                &LocationProduct::Other => match &parser {
                    XmlEvent::StartElement { name, .. } if name.local_name == "id" => {
                        location_product = LocationProduct::InId;
                    }
                    XmlEvent::StartElement { name, .. } if name.local_name == "category" => {
                        location_product = LocationProduct::InCategory;
                    }
                    XmlEvent::StartElement { name, .. } if name.local_name == "name" => {
                        location_product = LocationProduct::InName
                    }
                    XmlEvent::EndElement { name } => {
                        location_product = LocationProduct::Other;
                        println!("Exit product {:#?}", product)
                    }
                    _ => {}
                },
                LocationProduct::InName => match &parser {
                    XmlEvent::Characters(char) => {
                        product.name = char.clone();
                        println!("Got product.name {}", product.name)
                    }
                    XmlEvent::EndElement { .. } => location_product = LocationProduct::Other,
                    _ => {}
                },
                LocationProduct::InId => match &parser {
                    XmlEvent::Characters(char) => {
                        product.id = char.parse::<u32>().unwrap();
                        println!("The product.id is {}", product.id)
                    }
                    XmlEvent::EndElement { .. } => location_product = LocationProduct::Other,
                    _ => {}
                },
                LocationProduct::InCategory => match &parser {
                    XmlEvent::Characters(char) => {
                        product.category = char.clone();
                        println!("product.category {}", product.category)
                    }
                    XmlEvent::EndElement { .. } => location_product = LocationProduct::Other,
                    _ => {
                        //
                    }
                },
            },
            //
            LocationItem::InSales => match &location_sales {
                LocationSales::Other => match &parser {
                    XmlEvent::StartElement { name, .. } if name.local_name == "id" => {
                        location_sales = LocationSales::InId;
                    }
                    XmlEvent::StartElement { name, .. } if name.local_name == "product-id" => {
                        location_sales = LocationSales::InProductId;
                    }
                    XmlEvent::StartElement { name, .. } if name.local_name == "date" => {
                        location_sales = LocationSales::InDate
                    }
                    XmlEvent::StartElement { name, .. } if name.local_name == "quantity" => {
                        location_sales = LocationSales::InQuantity
                    }
                    XmlEvent::StartElement { name, .. } if name.local_name == "unit" => {
                        location_sales = LocationSales::InUnit
                    }
                    XmlEvent::EndElement { name } if name.local_name == "sale" => {
                        location_sales = LocationSales::Other;
                        println!("Exit sales")
                    }
                    _ => {}
                },
                LocationSales::InId => match &parser {
                    XmlEvent::Characters(char) => {
                        sales.id = char.clone();
                        println!("Sales id {}", sales.id)
                    }
                    XmlEvent::EndElement { .. } => {
                        location_sales = LocationSales::Other;
                    }
                    _ => {}
                },
                LocationSales::InDate => match &parser {
                    XmlEvent::Characters(char) => {
                        sales.date = char.parse::<i64>().unwrap();
                        println!("Sales date {}", sales.date);
                    }
                    XmlEvent::EndElement { .. } => {
                        location_sales = LocationSales::Other;
                    }
                    _ => {}
                },
                LocationSales::InQuantity => match &parser {
                    XmlEvent::Characters(char) => {
                        sales.quantity = char.parse::<f64>().unwrap();
                        println!("Sales quantity {}", sales.quantity)
                    }
                    XmlEvent::EndElement { .. } => location_sales = LocationSales::Other,
                    _ => {}
                },
                LocationSales::InUnit => match &parser {
                    XmlEvent::Characters(char) => {
                        sales.unit = char.clone();
                        println!("Sales unit {}", sales.unit);
                    }
                    XmlEvent::EndElement { .. } => {
                        location_sales = LocationSales::Other;
                    }
                    _ => {}
                },
                LocationSales::InProductId => match &parser {
                    XmlEvent::Characters(char) => {
                        sales.product_id = char.parse::<u32>().unwrap();
                        println!("Sales product id {}", sales.product_id)
                    }
                    XmlEvent::EndElement { .. } => location_sales = LocationSales::Other,
                    _ => {}
                },
            },
        }
    }
}
