use crate::models::Product;

#[derive(Debug)]
enum Condition {
    PriceGreater(f64),
    PriceLess(f64),
    PriceEqual(f64),
    StockStatus(String),
    OnSale(bool),
    Category(String),
    TagContains(String),
    StockQuantityGreater(i64),
    StockQuantityLess(i64),
}

pub fn evaluate_segment(products: Vec<Product>, conditions_text: &str) -> Vec<Product> {
    let conditions = parse_conditions(conditions_text);
    
    products
        .into_iter()
        .filter(|product| matches_all_conditions(product, &conditions))
        .collect()
}

fn parse_conditions(text: &str) -> Vec<Condition> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| parse_single_condition(line.trim()))
        .collect()
}

fn parse_single_condition(line: &str) -> Option<Condition> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    
    if parts.len() < 3 {
        return None;
    }

    let field = parts[0];
    let operator = parts[1];
    let value = parts[2..].join(" ");

    match field {
        "price" => {
            let price_val = value.parse::<f64>().ok()?;
            match operator {
                ">" => Some(Condition::PriceGreater(price_val)),
                "<" => Some(Condition::PriceLess(price_val)),
                "=" => Some(Condition::PriceEqual(price_val)),
                _ => None,
            }
        }
        "stock_status" => {
            if operator == "=" {
                Some(Condition::StockStatus(value))
            } else {
                None
            }
        }
        "on_sale" => {
            if operator == "=" {
                let bool_val = value == "true";
                Some(Condition::OnSale(bool_val))
            } else {
                None
            }
        }
        "category" => {
            if operator == "=" {
                Some(Condition::Category(value))
            } else {
                None
            }
        }
        "tags" => {
            if operator == "contains" || operator == "=" {
                Some(Condition::TagContains(value))
            } else {
                None
            }
        }
        "stock_quantity" => {
            let qty = value.parse::<i64>().ok()?;
            match operator {
                ">" | ">=" => Some(Condition::StockQuantityGreater(qty)),
                "<" | "<=" => Some(Condition::StockQuantityLess(qty)),
                _ => None,
            }
        }
        _ => None,
    }
}

fn matches_all_conditions(product: &Product, conditions: &[Condition]) -> bool {
    conditions.iter().all(|condition| matches_condition(product, condition))
}

fn matches_condition(product: &Product, condition: &Condition) -> bool {
    match condition {
        Condition::PriceGreater(val) => {
            product.price.parse::<f64>().map(|p| p > *val).unwrap_or(false)
        }
        Condition::PriceLess(val) => {
            product.price.parse::<f64>().map(|p| p < *val).unwrap_or(false)
        }
        Condition::PriceEqual(val) => {
            product.price.parse::<f64>().map(|p| (p - val).abs() < 0.01).unwrap_or(false)
        }
        Condition::StockStatus(status) => {
            product.stock_status.to_lowercase() == status.to_lowercase()
        }
        Condition::OnSale(val) => product.on_sale == *val,
        Condition::Category(cat) => {
            product.category.as_ref().map(|c| c.to_lowercase().contains(&cat.to_lowercase())).unwrap_or(false)
        }
        Condition::TagContains(tag) => {
            product.tags.to_lowercase().contains(&tag.to_lowercase())
        }
        Condition::StockQuantityGreater(val) => {
            product.stock_quantity.map(|q| q > *val).unwrap_or(false)
        }
        Condition::StockQuantityLess(val) => {
            product.stock_quantity.map(|q| q < *val).unwrap_or(false)
        }
    }
}
