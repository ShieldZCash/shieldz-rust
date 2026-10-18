//! Sell from a catalog: a product, its price, a payment link, and an invoice
//! priced from line items.
//!
//!     SHIELDZ_API_KEY=sk_live_... cargo run --example catalog

use serde_json::json;
use shieldz::Shieldz;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shieldz = Shieldz::new(std::env::var("SHIELDZ_API_KEY").expect("set SHIELDZ_API_KEY"));
    // Optional, defaults to https://shieldz.cash/api/v1
    if let Ok(url) = std::env::var("SHIELDZ_BASE_URL") {
        shieldz = shieldz.with_base_url(url);
    }

    // 1. A product with its price ($49.99)
    let product = shieldz.products().create(json!({
        "name": "Blue hoodie",
        "description": "Heavyweight cotton, unisex.",
        "default_price_data": { "unit_amount_usd_cents": 4999 },
    }))?;
    let product_id = product["id"].as_str().unwrap().to_string();
    println!(
        "product {} {}",
        product_id,
        product["default_price"]["id"].as_str().unwrap_or_default()
    );

    // 2. Change the price. Prices never change, so this adds a new price,
    //    archives the old one and moves payment links to it.
    let product = shieldz.products().update(
        &product_id,
        json!({ "default_price_data": { "unit_amount_usd_cents": 3999 } }),
    )?;
    let price_id = product["default_price"]["id"].as_str().unwrap().to_string();
    println!(
        "new price {} {}",
        price_id, product["default_price"]["unit_amount_usd_cents"]
    );

    // 3. A second price for the same product, then archive it
    let bundle = shieldz
        .prices()
        .create(json!({ "product": product_id, "unit_amount_usd_cents": 8999 }))?;
    shieldz
        .prices()
        .update(bundle["id"].as_str().unwrap(), json!({ "active": false }))?;
    let prices = shieldz.prices().list(&[("product", product_id.clone())])?;
    for p in prices["data"].as_array().unwrap() {
        let state = if p["active"] == true {
            "active"
        } else {
            "archived"
        };
        println!(
            "price {} {} {}",
            p["id"].as_str().unwrap_or_default(),
            p["unit_amount_usd_cents"],
            state
        );
    }

    // 4. A payment link: the buyer picks 1-5, and we ask for a shipping address
    let link = shieldz.payment_links().create(json!({
        "line_items": [{
            "product": product_id,
            "quantity": 1,
            "adjustable_quantity": { "enabled": true, "minimum": 1, "maximum": 5 },
        }],
        "collect_shipping_address": true,
        "after_completion": {
            "type": "hosted_confirmation",
            "hosted_confirmation": { "custom_message": "Thanks! We ship within 2 days." },
        },
    }))?;
    let link_id = link["id"].as_str().unwrap();
    println!("link {}", link["url"].as_str().unwrap_or_default());
    println!(
        "buy button: <button data-shieldz-link=\"{}\">Buy now</button>",
        link_id
    );

    // 5. Your own server, your own cart: an invoice priced from line items
    let invoice = shieldz.invoices().create(json!({
        "line_items": [
            { "price": price_id, "quantity": 2 },
            { "price_data": { "name": "Gift wrap", "unit_amount_usd_cents": 300 } },
        ],
        "client_reference_id": "A-1043",
    }))?;
    println!(
        "invoice {} {} {}",
        invoice["id"].as_str().unwrap_or_default(),
        invoice["amount_usd_cents"],
        invoice["pay_url"].as_str().unwrap_or_default()
    );

    // 6. Turn the link off and archive the product
    shieldz
        .payment_links()
        .update(link_id, json!({ "active": false }))?;
    shieldz
        .products()
        .update(&product_id, json!({ "active": false }))?;

    // Errors come back as ShieldzError with a machine-readable code
    match shieldz
        .prices()
        .update(&price_id, json!({ "unit_amount_usd_cents": 1 }))
    {
        Err(e) => println!("error {} {} {:?}", e.status, e.code, e.param),
        Ok(_) => println!("unexpected success"),
    }
    Ok(())
}
