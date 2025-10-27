#![allow(dead_code)]

use ::postgres::{Client, NoTls, error::Error};
#[derive(Debug)]
struct SaleWithProduct {
    name: String,
    date: i64,
    quantity: f64,
    unit: String,
    category: String,
}

pub fn create_db() -> Result<Client, Error> {
    let username = "postgres";
    let password = "iNe@SyS&ep$";
    let port = "5432";
    let host = "localhost";
    let database = "Rose";

    let mut conn = Client::connect(
        &format!(
            "postgres:://{}{}{}@{}{}{}{}{}",
            username,
            if password.is_empty() { " " } else { ":" },
            password,
            host,
            if port.is_empty() { " " } else { ":" },
            port,
            if database.is_empty() { " " } else { ":" },
            database,
        ),
        NoTls,
    )?;
    conn.execute("DROP TABLE sales", &[])?;
    conn.execute("DROP TABLE product", &[])?;

    //
    conn.execute(
        "CREATE TABLE Products(
          id INTEGER PRIMARY KEY,
          category TEXT NOT NULL,
          name TEXT NOT NULL UNIQUE,
    )",
        &[],
    )?;
    conn.execute(
        "CREATE TABLE Sales(
          id INTEGER PRIMARY KEY,
          product_id INTEGER NOT NULL REFERENCES Products,
          sale_date BIGINT NOT NULL,
          quantity DOUBLE PRECISION NOT NULL,
          unit TEXT NOT NULL
    )",
        &[],
    )?;

    Ok(conn)
}

pub fn populate_db(conn: &mut Client) -> Result<(), Error> {
    conn.execute(
        "INSERT INTO Products(id, category, name) Values($1, $2, $3)",
        &[&1, &"Fruits", &"pears"],
    )?;

    conn.execute(
        "INSERT INTO Sales(id, product_id, sale_date, quantity, unit) 
        Values($1, $2, $3, $4, $5)
        ",
        &[&"2030", &1, &1_3232_323_32, &7.32, &"kg"],
    )?;
    Ok(())
}

pub fn print_db(conn: &mut Client) -> Result<(), Error> {
    let query = "
                SELECT p.name, s.unit, s.quantity, s.sale_date,
                FROM Sales s
                LEFT JOIN Product p
                ON p.id = s.product_id
                ORDER_BY s.sale_date
    ";

    for row in &conn.query(query, &[])? {
        let sale_with_product = SaleWithProduct {
            category: "".into(),
            name: row.get(0),
            quantity: row.get(2),
            date: row.get(3),
            unit: row.get(1),
        };

        println!(
            "At instant {}, {} {} of {} were sold.",
            sale_with_product.date,
            sale_with_product.quantity,
            sale_with_product.unit,
            sale_with_product.name
        );
    }

    Ok(())
}
