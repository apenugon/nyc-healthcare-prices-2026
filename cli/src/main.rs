use serde_json::{json, Value};
use std::env;

const MCP_URL: &str = "https://patientprices.com/mcp";

fn call_mcp(tool_name: &str, arguments: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("patientprices-nyc-cli/0.1.0")
        .build()?;
    let payload = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": arguments
        }
    });
    let resp: Value = client.post(MCP_URL).json(&payload).send()?.json()?;
    Ok(resp)
}

fn print_usage() {
    eprintln!("PatientPrices NYC CLI (queries free zero-auth MCP at {})", MCP_URL);
    eprintln!("Usage:");
    eprintln!("  patientprices-nyc-cli estimate <query> [plan_id] [zip]");
    eprintln!("  patientprices-nyc-cli bill <cpt_code> [billed_usd]");
    eprintln!("  patientprices-nyc-cli plans [insurer_filter]");
    eprintln!("\nExamples:");
    eprintln!("  patientprices-nyc-cli estimate \"knee MRI\" aetna-hdhp-hsa 11215");
    eprintln!("  patientprices-nyc-cli bill 72148 2400");
    eprintln!("  patientprices-nyc-cli plans Aetna");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        std::process::exit(1);
    }

    let resp = match args[0].as_str() {
        "estimate" => {
            let query = args.get(1).ok_or("Missing <query>")?;
            let plan_id = args.get(2).map(String::as_str).unwrap_or("uhc-choice-plus-hdhp");
            let location = args.get(3).map(String::as_str).unwrap_or("10016");
            call_mcp(
                "estimate_nyc_care_cost",
                json!({ "query": query, "plan_id": plan_id, "location": location, "limit": 10 }),
            )?
        }
        "bill" => {
            let code = args.get(1).ok_or("Missing <cpt_code>")?;
            let mut obj = json!({ "code": code });
            if let Some(b) = args.get(2).and_then(|s| s.parse::<f64>().ok()) {
                obj["billed_amount"] = json!(b);
            }
            call_mcp("check_nyc_medical_bill_cpt", obj)?
        }
        "plans" => {
            let insurer = args.get(1).map(String::as_str).unwrap_or("");
            call_mcp("list_nyc_insurance_plans", json!({ "insurer": insurer }))?
        }
        _ => {
            print_usage();
            std::process::exit(1);
        }
    };

    if let Some(sc) = resp.pointer("/result/structuredContent") {
        println!("{}", serde_json::to_string_pretty(sc)?);
    } else {
        println!("{}", serde_json::to_string_pretty(&resp)?);
    }
    Ok(())
}
