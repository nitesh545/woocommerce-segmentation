use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Product {
    id: i64,
    title: String,
    price: String,
    stock_status: String,
    stock_quantity: Option<i64>,
    category: Option<String>,
    tags: String,
    on_sale: bool,
    created_at: String,
}

#[derive(Serialize)]
struct SegmentRequest {
    conditions: String,
}

#[derive(Deserialize)]
struct SegmentResponse {
    products: Vec<Product>,
    count: usize,
}

#[component]
fn App() -> impl IntoView {
    let (products, set_products) = create_signal(Vec::<Product>::new());
    let (conditions, set_conditions) = create_signal(String::from(""));
    let (filtered_products, set_filtered_products) = create_signal(None::<Vec<Product>>);
    let (loading, set_loading) = create_signal(false);
    let (result_json, set_result_json) = create_signal(String::new());

    let api_base = option_env!("API_BASE_URL").unwrap_or("http://localhost:8080");
    //let api_base = "https;://woocommerce-segmentation.onrender.com";

    // Load products on mount
    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(&format!("{}/api/products", api_base))
                .send()
                .await
            {
                if let Ok(prods) = response.json::<Vec<Product>>().await {
                    set_products.set(prods);
                }
            }
        });
    });

    let evaluate_segment = move |_| {
        set_loading.set(true);
        let conditions_val = conditions.get();

        spawn_local(async move {
            let request = SegmentRequest {
                conditions: conditions_val,
            };

            if let Ok(response) = Request::post(&format!("{}/api/segments/evaluate", api_base))
                .json(&request)
                .unwrap()
                .send()
                .await
            {
                if let Ok(result) = response.json::<SegmentResponse>().await {
                    let json_str = serde_json::to_string_pretty(&result.products)
                        .unwrap_or_else(|_| "{}".to_string());
                    set_result_json.set(json_str);
                    set_filtered_products.set(Some(result.products));
                }
            }
            set_loading.set(false);
        });
    };

    let reset = move |_| {
        set_conditions.set(String::new());
        set_filtered_products.set(None);
        set_result_json.set(String::new());
    };

    view! {
        <div class="container" style="max-width: 1200px; margin: 0 auto; padding: 20px; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;">
            <h1 style="text-align: center; color: #333; margin-bottom: 30px;">
                "WooCommerce Product Segmentation"
            </h1>

            <div style="background: white; border-radius: 8px; padding: 30px; box-shadow: 0 2px 8px rgba(0,0,0,0.1); margin-bottom: 30px;">
                <h2 style="margin-top: 0; color: #444;">
                    "Define Filter Conditions"
                </h2>
                <p style="color: #666; margin-bottom: 15px;">
                    "Enter filter rules (one per line):"
                </p>

                <textarea
                    placeholder="price > 5000\ncategory = Smartphones\nstock_status = instock\nbrand != Samsung\nrating >= 4.0"
                    style="width: 100%; height: 150px; padding: 12px; border: 1px solid #ddd; border-radius: 4px; font-family: monospace; font-size: 14px; resize: vertical;"
                    on:input=move |ev| {
                        set_conditions.set(event_target_value(&ev));
                    }
                    prop:value=move || conditions.get()
                />

                <p style="color: #888; font-size: 13px; margin: 10px 0;">
                    <strong>"Examples:"</strong> " price > 5000, category = Smartphones, stock_status = instock"
                </p>

                <div style="display: flex; gap: 10px; margin-top: 15px;">
                    <button
                        on:click=evaluate_segment
                        disabled=move || loading.get()
                        style="flex: 1; background: #2563eb; color: white; border: none; padding: 12px 24px; border-radius: 4px; font-size: 16px; cursor: pointer; font-weight: 500;"
                    >
                        {move || if loading.get() { "⏳ Evaluating..." } else { "▼ Evaluate Filter" }}
                    </button>

                    <button
                        on:click=reset
                        style="background: #6b7280; color: white; border: none; padding: 12px 24px; border-radius: 4px; font-size: 16px; cursor: pointer;"
                    >
                        "↻ Reset"
                    </button>
                </div>

                <div style="background: #f3f4f6; padding: 12px; border-radius: 4px; margin-top: 15px; font-size: 13px;">
                    <strong>"Supported operators:"</strong> " =, !=, >, <, >=, <="
                </div>
            </div>

            {move || {
                if let Some(filtered) = filtered_products.get() {
                    view! {
                        <div style="background: white; border-radius: 8px; padding: 30px; box-shadow: 0 2px 8px rgba(0,0,0,0.1); margin-bottom: 30px;">
                            <h2 style="margin-top: 0; color: #444;">
                                {format!("Filtered Results ({} products)", filtered.len())}
                            </h2>

                            <details style="margin-top: 15px;">
                                <summary style="cursor: pointer; color: #2563eb; font-weight: 500;">
                                    "View JSON Output"
                                </summary>
                                <pre style="background: #1e293b; color: #e2e8f0; padding: 15px; border-radius: 4px; overflow-x: auto; margin-top: 10px; font-size: 13px;">
                                    {result_json.get()}
                                </pre>
                            </details>
                        </div>
                    }.into_view()
                } else {
                    view! { <div></div> }.into_view()
                }
            }}

            <div style="background: white; border-radius: 8px; padding: 30px; box-shadow: 0 2px 8px rgba(0,0,0,0.1);">
                <h2 style="margin-top: 0; color: #444;">
                    {move || {
                        if filtered_products.get().is_some() {
                            "Filtered Products".to_string()
                        } else {
                            format!("All Products ({})", products.get().len())
                        }
                    }}
                </h2>

                <div style="display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 20px;">
                    <For
                        each=move || {
                            filtered_products.get().unwrap_or_else(|| products.get())
                        }
                        key=|product| product.id
                        children=move |product: Product| {
                            view! {
                                <div style="border: 1px solid #e5e7eb; border-radius: 6px; padding: 16px; transition: box-shadow 0.2s; hover: box-shadow: 0 4px 12px rgba(0,0,0,0.1);">
                                    <h3 style="margin: 0 0 10px 0; color: #1f2937; font-size: 16px; line-height: 1.4;">
                                        {product.title.clone()}
                                    </h3>

                                    <div style="font-size: 24px; font-weight: bold; color: #059669; margin: 8px 0;">
                                        {"$"}{product.price.clone()}
                                    </div>

                                    <div style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; color: #6b7280;">
                                        <div>
                                            <strong>"Stock:"</strong> " "
                                            <span style={format!("color: {}; font-weight: 500;",
                                                if product.stock_status == "instock" { "#059669" } else { "#dc2626" }
                                            )}>
                                                {product.stock_status.clone()}
                                            </span>
                                        </div>

                                        {product.stock_quantity.map(|qty| view! {
                                            <div>
                                                <strong>"Quantity:"</strong> " " {qty.to_string()}
                                            </div>
                                        })}

                                        {product.category.clone().map(|cat| view! {
                                            <div>
                                                <strong>"Category:"</strong> " " {cat}
                                            </div>
                                        })}

                                        {if product.on_sale {
                                            view! {
                                                <div style="color: #dc2626; font-weight: 600;">
                                                    "🏷️ ON SALE"
                                                </div>
                                            }.into_view()
                                        } else {
                                            view! { <div></div> }.into_view()
                                        }}
                                    </div>
                                </div>
                            }
                        }
                    />
                </div>
            </div>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> })
}
