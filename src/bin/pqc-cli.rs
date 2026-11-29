//! pqc-cli: Post-Quantum Cryptography CLI tool
//! Использование: pqc-cli generate|sign|verify

use pqc_migrate::{generate_pqc_keys, sign_message, verify_signature};
use std::fs;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("Использование: pqc-cli <generate|sign|verify>");
        return;
    }

    match args[1].as_str() {
        "generate" => {
            let keys = generate_pqc_keys();
            let json = serde_json::to_string_pretty(&keys).unwrap();
            fs::write("pqc_keys.json", &json).unwrap();
            println!("✅ PQC ключи сгенерированы: pqc_keys.json");
            println!("   Kyber1024 PK: {} bytes", keys.kyber_public.len());
            println!("   Dilithium5 PK: {} bytes", keys.dilithium_public.len());
        }
        "sign" => {
            if args.len() < 3 {
                println!("Использование: pqc-cli sign <message>");
                return;
            }
            let keys_json = fs::read_to_string("pqc_keys.json").unwrap();
            let keys: pqc_migrate::PqcKeyPair = serde_json::from_str(&keys_json).unwrap();
            let message = args[2].as_bytes();
            let signed = sign_message(&keys.dilithium_secret, message);
            fs::write("message.sig", &signed).unwrap();
            println!("✅ Подпись создана: message.sig ({} bytes)", signed.len());
        }
        "verify" => {
            let keys_json = fs::read_to_string("pqc_keys.json").unwrap();
            let keys: pqc_migrate::PqcKeyPair = serde_json::from_str(&keys_json).unwrap();
            let signed = fs::read("message.sig").unwrap();
            match verify_signature(&keys.dilithium_public, &signed) {
                Ok(msg) => println!("✅ Подпись верна! Сообщение: {}", String::from_utf8_lossy(&msg)),
                Err(e) => println!("❌ Ошибка: {}", e),
            }
        }
        _ => println!("Неизвестная команда: {}", args[1]),
    }
}
