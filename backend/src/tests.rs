#[cfg(test)]
mod tests {
    use crate::models::Product;
    use crate::segment_evaluator::evaluate_segment;

    fn mock_product(id: i64, price: &str, stock_status: &str, on_sale: bool) -> Product {
        Product {
            id,
            title: format!("Product {}", id),
            price: price.to_string(),
            stock_status: stock_status.to_string(),
            stock_quantity: Some(10),
            category: Some("Electronics".to_string()),
            tags: "[\"tag1\"]".to_string(),
            on_sale,
            created_at: "2024-01-01T00:00:00".to_string(),
        }
    }

    #[test]
    fn test_price_greater_than() {
        let products = vec![
            mock_product(1, "1500", "instock", false),
            mock_product(2, "500", "instock", false),
        ];

        let result = evaluate_segment(products, "price > 1000");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, 1);
    }

    #[test]
    fn test_stock_status_filter() {
        let products = vec![
            mock_product(1, "100", "instock", false),
            mock_product(2, "200", "outofstock", false),
        ];

        let result = evaluate_segment(products, "stock_status = instock");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].stock_status, "instock");
    }

    #[test]
    fn test_multiple_conditions() {
        let products = vec![
            mock_product(1, "1500", "instock", true),
            mock_product(2, "1500", "outofstock", true),
            mock_product(3, "500", "instock", true),
        ];

        let conditions = "price > 1000\nstock_status = instock\non_sale = true";
        let result = evaluate_segment(products, conditions);
        
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, 1);
    }

    #[test]
    fn test_on_sale_filter() {
        let products = vec![
            mock_product(1, "100", "instock", true),
            mock_product(2, "200", "instock", false),
        ];

        let result = evaluate_segment(products, "on_sale = true");
        assert_eq!(result.len(), 1);
        assert!(result[0].on_sale);
    }
}
