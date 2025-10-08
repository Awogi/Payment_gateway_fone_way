use Payment_gateway_Fone_pay::PaymentRequest;
use chrono::prelude::*;
use std::fs;

fn main() {
    // Use MM/dd/yyyy format (most common for FonePay)
    let date = Utc::now().format("%m/%d/%Y").to_string();
    println!("Using date format: {}", date);

    let payment = PaymentRequest {
        pid: "NBQM",
        md: "P",
        prn: "TXN12345",
        amt: "1000.00",
        crn: "NPR",
        dt: &date,
        r1: "Test Payment",
        r2: "N/A",
        ru: "https://yourwebsite.com/return",
        secret_key: "NBQM@1234",
    };

    // Generate GET URL (for reference)
    let url = payment.generate_url("https://clientapi.fonepay.com/api/merchantRequest");
    println!("GET URL: {}", url);

    // Generate HTML form for POST submission
    let html_form = payment.generate_html_form("https://clientapi.fonepay.com/api/merchantRequest");
    
    // Save HTML form to file
    match fs::write("fonepay_payment.html", &html_form) {
        Ok(_) => {
            println!("\n✅ HTML form saved to 'fonepay_payment.html'");
            println!("📄 Open this file in your browser to submit POST request");
        },
        Err(e) => println!("❌ Error saving HTML file: {}", e),
    }

    // Try different API endpoints
    let endpoints = [
        "https://clientapi.fonepay.com/api/merchantRequest",
        "https://fonepay.com/api/merchantRequest", 
        "https://payment.fonepay.com/api/merchantRequest",
        "https://test.fonepay.com/api/merchantRequest",
    ];

    println!("\n=== TRYING DIFFERENT ENDPOINTS ===");
    for (i, endpoint) in endpoints.iter().enumerate() {
        let html = payment.generate_html_form(endpoint);
        let filename = format!("fonepay_test_{}.html", i + 1);
        match fs::write(&filename, &html) {
            Ok(_) => println!("✅ Created {} for endpoint: {}", filename, endpoint),
            Err(e) => println!("❌ Error creating {}: {}", filename, e),
        }
    }

    println!("\n=== DEBUGGING INFO ===");
    println!("DV Hash: {}", payment.generate_dv());
    println!("Raw data: {},{},{},{},{},{},{},{},{}", 
        payment.pid, payment.md, payment.prn, payment.amt, 
        payment.crn, payment.dt, payment.r1, payment.r2, payment.ru);

    println!("\n=== NEXT STEPS ===");
    println!("1. Open 'fonepay_payment.html' in your browser");
    println!("2. If that fails, try the other test files");
    println!("3. If all fail, contact FonePay support with these details:");
    println!("   - Merchant ID: NBQM");
    println!("   - Error: Invalid Merchant Code");
    println!("   - Request type: POST form submission");
}