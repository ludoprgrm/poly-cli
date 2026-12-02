use std::io::{self, Write};

// Secrets internes (à personnaliser avant compilation)
const SECRET_SALT_1: &[u8] = b"K9#mP2$vL8@qR5!xZ1";
const SECRET_SALT_2: &[u8] = b"w7&N4*jT6^bY3%hG9";

fn main() {
    println!("=== Générateur de numéros de série ===\n");

    // 1. Demande du nom / identifiant du logiciel
    let product_id = prompt("Nom / identifiant du logiciel à protéger : ");
    if product_id.is_empty() {
        eprintln!("Erreur : l'identifiant du logiciel ne peut pas être vide.");
        std::process::exit(1);
    }

    // 2. Demande de la date d'expiration
    let exp_str = prompt("Date d'expiration (format AAAA-MM-JJ, ex: 2027-12-31) : ");
    let exp_ts = match parse_date_to_unix_ts(&exp_str) {
        Some(ts) => ts,
        None => {
            eprintln!("Erreur : date invalide. Utilisez le format AAAA-MM-JJ (ex: 2027-12-31).");
            std::process::exit(1);
        }
    };

    // 3. Génération d'un lot de 10 numéros de série
    let count = 10;
    let serials = poly_generator::generate_poly_batch(&product_id, exp_ts, SECRET_SALT_1, SECRET_SALT_2, count);

    println!(
        "\n--- {} numéros de série générés pour '{}' (expire le {}) ---",
        count, product_id, exp_str
    );
    for (i, serial) in serials.iter().enumerate() {
        println!("{:2}. {}", i + 1, serial);
    }

    // 4. Vérification automatique du premier code généré
    if let Some(first) = serials.first() {
        match poly_verifier::verify_poly_serial(first, &product_id, SECRET_SALT_1, SECRET_SALT_2) {
            Ok(days_left) => println!(
                "\n[Test OK] Premier code validé ({} jours restants avant expiration).",
                days_left
            ),
            Err(e) => println!("\n[Test ÉCHEC] Erreur de vérification : {:?}", e),
        }
    }
}

/// Affiche une question et lit la réponse utilisateur sur une ligne
fn prompt(label: &str) -> String {
    print!("{}", label);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

/// Convertit une date "AAAA-MM-JJ" en timestamp Unix (fin de journée à 23:59:59 UTC) sans crate externe
fn parse_date_to_unix_ts(date_str: &str) -> Option<u64> {
    let parts: Vec<&str> = date_str.split('-').collect();
    if parts.len() != 3 {
        return None;
    }

    let year: i64 = parts[0].parse().ok()?;
    let month: u32 = parts[1].parse().ok()?;
    let day: u32 = parts[2].parse().ok()?;

    if !(2026..=2200).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let max_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap { 29 } else { 28 },
        _ => return None,
    };

    if day > max_days {
        return None;
    }

    // Calcul du nombre de jours depuis le 01/01/1970 (algorithme civil Howard Hinnant)
    let y = if month <= 2 { year - 1 } else { year };
    let m = if month <= 2 { month + 9 } else { month - 3 } as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * m + 2) / 5 + (day as i64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days_since_epoch = era * 146097 + doe - 719468;

    if days_since_epoch < 0 {
        return None;
    }

    // Fin de journée UTC (23:59:59)
    Some((days_since_epoch as u64) * 86400 + 86399)
}
