use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{NaiveDate, TimeZone, Utc};
use primera_loyalty_be::common::i18n::{
    all_message_keys, msg, t, t_args, Locale, REQUEST_LOCALE,
};
use primera_loyalty_be::common::pagination::PaginationParams;
use primera_loyalty_be::common::request_id::sanitize_or_generate_request_id;
use primera_loyalty_be::common::sort::{normalize_sort_direction, SortDirection};
use primera_loyalty_be::common::time::{to_vn_date, vn_day_utc_bounds};
use primera_loyalty_be::common::validation::{FieldError, ValidateRequest};

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
}

#[test]
fn enforces_foxgo_layered_directory_structure() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let required_layers = [
        "constants",
        "common",
        "domain",
        "models",
        "repositories",
        "services",
        "controllers",
        "router",
        "seed",
    ];

    for layer in required_layers {
        let dir = src.join(layer);
        assert!(
            dir.is_dir(),
            "Required FoxGo layer directory 'src/{layer}/' is missing"
        );
        assert!(
            dir.join("mod.rs").exists(),
            "Required layer 'src/{layer}/mod.rs' is missing"
        );
    }

    assert!(
        !src.join("modules").exists(),
        "Legacy 'src/modules/' directory must not exist"
    );
    assert!(
        !src.join("router.rs").exists(),
        "Legacy monolithic 'src/router.rs' must not exist (use src/router/)"
    );
    assert!(
        !src.join("dtos").exists(),
        "Top-level 'src/dtos/' must not exist; co-locate DTOs inside src/services/<module>_service/dtos/"
    );
}

#[test]
fn enforces_foxgo_service_dto_and_repository_folder_conventions() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    let services_dir = src.join("services");
    let mut service_folder_count = 0usize;
    for entry in fs::read_dir(&services_dir).expect("read src/services").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "mod.rs" {
            continue;
        }
        assert!(
            path.is_dir() && name.ends_with("_service"),
            "Every entry in src/services/ (except mod.rs) must be a '<module>_service/' folder, found '{name}'"
        );
        service_folder_count += 1;
        assert!(
            path.join("mod.rs").exists(),
            "Service folder 'src/services/{name}/' must contain mod.rs"
        );

        let has_service_impl = fs::read_dir(&path)
            .expect("read service folder")
            .flatten()
            .any(|f| {
                let p = f.path();
                p.is_file()
                    && p.extension().and_then(|e| e.to_str()) == Some("rs")
                    && f.file_name() != "mod.rs"
            });
        assert!(
            has_service_impl,
            "Service folder 'src/services/{name}/' must contain at least one service .rs file"
        );

        let dtos_dir = path.join("dtos");
        assert!(
            dtos_dir.is_dir() && dtos_dir.join("mod.rs").exists(),
            "Service folder 'src/services/{name}/' must contain a 'dtos/' subfolder with dtos/mod.rs"
        );
        let has_dto_file = fs::read_dir(&dtos_dir)
            .expect("read dtos subfolder")
            .flatten()
            .any(|f| {
                let fname = f.file_name().to_string_lossy().to_string();
                f.path().is_file() && fname.ends_with("_dto.rs")
            });
        assert!(
            has_dto_file,
            "DTO folder 'src/services/{name}/dtos/' must contain at least one '*_dto.rs' file"
        );
    }
    assert!(
        service_folder_count >= 14,
        "Expected at least 14 service folders in src/services/, found {service_folder_count}"
    );

    let repos_dir = src.join("repositories");
    let mut repo_folder_count = 0usize;
    for entry in fs::read_dir(&repos_dir).expect("read src/repositories").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "mod.rs" {
            continue;
        }
        assert!(
            path.is_dir() && name.ends_with("_repository"),
            "Every entry in src/repositories/ (except mod.rs) must be a '<module>_repository/' folder, found '{name}'"
        );
        repo_folder_count += 1;
        assert!(
            path.join("mod.rs").exists(),
            "Repository folder 'src/repositories/{name}/' must contain mod.rs"
        );
        let has_repo_impl = fs::read_dir(&path)
            .expect("read repository folder")
            .flatten()
            .any(|f| {
                let p = f.path();
                p.is_file()
                    && p.extension().and_then(|e| e.to_str()) == Some("rs")
                    && f.file_name() != "mod.rs"
            });
        assert!(
            has_repo_impl,
            "Repository folder 'src/repositories/{name}/' must contain at least one repository .rs file"
        );
    }
    let has_base_repo = repos_dir
        .join("base_repository")
        .join("base_repository.rs")
        .exists();
    assert!(
        has_base_repo,
        "Generic FoxGo 'src/repositories/base_repository/base_repository.rs' is required"
    );
    assert!(
        repo_folder_count >= 22,
        "Expected at least 22 repository folders (base_repository + 21 domain repos) in src/repositories/, found {repo_folder_count}"
    );

    let entities_dir = src.join("models").join("entities");
    assert!(
        entities_dir.is_dir() && entities_dir.join("mod.rs").exists(),
        "SeaORM entities directory 'src/models/entities/' with mod.rs is required"
    );
    let entity_count = fs::read_dir(&entities_dir)
        .expect("read src/models/entities")
        .flatten()
        .filter(|f| {
            let name = f.file_name().to_string_lossy().to_string();
            f.path().is_file() && name.ends_with(".rs") && name != "mod.rs" && name != "prelude.rs"
        })
        .count();
    assert!(
        entity_count >= 21,
        "Expected at least 21 SeaORM entity files in src/models/entities/, found {entity_count}"
    );
}

#[test]
fn enforces_strict_layer_isolation_zero_sql_outside_repositories_and_zero_axum_in_data_layers() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs_files(&src, &mut files);

    for file in files {
        let rel = file
            .strip_prefix(&src)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(&file).expect("read source file");

        assert!(
            !content.contains("sqlx::query"),
            "Raw sqlx::query detected in '{rel}' (use SeaORM Entities & BaseRepository inside src/repositories/)"
        );

        let is_data_or_model_layer =
            rel.starts_with("repositories/") || rel.starts_with("models/");
        if !is_data_or_model_layer {
            assert!(
                !content.contains("EntityTrait")
                    && !content.contains("ActiveModelTrait")
                    && !content.contains("FromQueryResult::find_by_statement")
                    && !content.contains("Statement::from_"),
                "Direct SeaORM query/statement coupling detected outside src/repositories/ in '{rel}'"
            );
        }

        let is_data_or_domain_layer = rel.starts_with("repositories/")
            || rel.starts_with("models/")
            || rel.starts_with("domain/")
            || rel.starts_with("constants/")
            || rel.contains("/dtos/");

        if is_data_or_domain_layer {
            assert!(
                !content.contains("use axum::"),
                "HTTP framework coupling ('use axum::') detected in data/domain file '{rel}'"
            );
        }
    }
}

#[test]
fn enforces_small_readable_files_max_250_lines() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs_files(&src, &mut files);

    let mut violations = Vec::new();
    for file in files {
        let rel = file
            .strip_prefix(&src)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(&file).expect("read source file");
        let line_count = content.lines().count();
        if line_count > 250 {
            violations.push(format!("{rel}: {line_count} lines"));
        }
    }

    assert!(
        violations.is_empty(),
        "Files exceeding 250-line readability limit:\n{}",
        violations.join("\n")
    );
}

#[test]
fn pagination_and_sort_primitives_clamp_safely() {
    let norm = PaginationParams {
        page: Some(0),
        per_page: Some(500),
    }
    .normalized();
    assert_eq!(norm.page, 1);
    assert_eq!(norm.per_page, 100);
    assert_eq!(norm.limit, 100);
    assert_eq!(norm.offset, 0);

    let norm2 = PaginationParams {
        page: Some(3),
        per_page: Some(15),
    }
    .normalized();
    assert_eq!(norm2.offset, 30);

    assert_eq!(
        normalize_sort_direction(Some("ASC"), SortDirection::Desc),
        "ASC"
    );
    assert_eq!(
        normalize_sort_direction(Some("desc"), SortDirection::Asc),
        "DESC"
    );
    assert_eq!(
        normalize_sort_direction(Some("DROP TABLE;"), SortDirection::Desc),
        "DESC"
    );
}

#[tokio::test]
async fn i18n_locale_parsing_and_vi_en_parity() {
    assert_eq!(Locale::from_accept_language(None), Locale::Vi);
    assert_eq!(
        Locale::from_accept_language(Some("en-US,en;q=0.9,vi;q=0.8")),
        Locale::En
    );
    assert_eq!(Locale::from_accept_language(Some("vi-VN")), Locale::Vi);

    let keys = all_message_keys();
    assert!(
        keys.len() >= 120,
        "Expected full bilingual catalog (>= 120 keys), found {}",
        keys.len()
    );

    let mut seen = HashSet::new();
    for key in keys {
        assert!(seen.insert(key), "Duplicate i18n key detected: {key}");
        let vi = msg(Locale::Vi, key);
        let en = msg(Locale::En, key);
        assert!(!vi.trim().is_empty(), "Missing VI message for key {key}");
        assert!(!en.trim().is_empty(), "Missing EN message for key {key}");
        assert_ne!(vi, "Yêu cầu không hợp lệ", "Fallback VI hit for key {key}");
        assert_ne!(en, "Invalid request", "Fallback EN hit for key {key}");
        assert_ne!(
            vi, en,
            "VI and EN messages should be distinct for key {key}"
        );
        for idx in 0..5 {
            let ph = format!("{{{idx}}}");
            assert_eq!(
                vi.contains(&ph),
                en.contains(&ph),
                "Placeholder {ph} mismatch between VI and EN for key {key}"
            );
        }
    }

    let en_val = REQUEST_LOCALE
        .scope(Locale::En, async {
            (
                t("missing_auth"),
                t_args("ctrl.rule.published", &["3"]),
            )
        })
        .await;
    assert_eq!(en_val.0, "Missing Authorization header");
    assert_eq!(en_val.1, "Published loyalty rule policy v3");
}

fn has_vietnamese_diacritic(line: &str) -> bool {
    line.chars().any(|c| {
        matches!(
            c,
            '\u{00C0}'..='\u{00FF}'
                | '\u{0102}'..='\u{0103}'
                | '\u{0110}'..='\u{0111}'
                | '\u{0128}'..='\u{0129}'
                | '\u{0168}'..='\u{0169}'
                | '\u{01A0}'..='\u{01A1}'
                | '\u{01AF}'..='\u{01B0}'
                | '\u{1EA0}'..='\u{1EF9}'
        )
    })
}

#[test]
fn enforces_zero_hardcoded_vietnamese_outside_i18n_and_seed() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let checked_dirs = ["common", "domain", "controllers", "services", "repositories"];
    let mut violations = Vec::new();

    for dir in checked_dirs {
        let mut files = Vec::new();
        collect_rs_files(&src.join(dir), &mut files);
        for file in files {
            let rel = file
                .strip_prefix(&src)
                .unwrap_or(&file)
                .to_string_lossy()
                .replace('\\', "/");
            if rel.starts_with("common/i18n/")
                || rel.starts_with("repositories/seed_repository/")
                || rel == "repositories/tenant_repository/tenant_provisioning_repo.rs"
            {
                continue;
            }
            let content = fs::read_to_string(&file).expect("read source file");
            for (idx, line) in content.lines().enumerate() {
                let code_part = line.split("//").next().unwrap_or("");
                if has_vietnamese_diacritic(code_part) {
                    violations.push(format!("{rel}:{}: {}", idx + 1, line.trim()));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Hardcoded Vietnamese text detected outside common/i18n and seed:\n{}",
        violations.join("\n")
    );
}

#[test]
fn enforces_try_catch_boundaries_on_all_controllers_and_services() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut violations = Vec::new();

    let mut controller_files = Vec::new();
    collect_rs_files(&src.join("controllers"), &mut controller_files);
    for file in controller_files {
        let rel = file
            .strip_prefix(&src)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        if rel.ends_with("/mod.rs") {
            continue;
        }
        let content = fs::read_to_string(&file).expect("read controller");
        let pub_async_fns = content
            .lines()
            .filter(|l| l.trim_start().starts_with("pub async fn "))
            .count();
        let pub_sync_fns = content
            .lines()
            .filter(|l| l.trim_start().starts_with("pub fn "))
            .count();
        let wrapped = content.matches("try_controller(").count();
        if pub_sync_fns > 0 || pub_async_fns == 0 || wrapped != pub_async_fns {
            violations.push(format!(
                "{rel}: pub_async_fn={pub_async_fns}, pub_sync_fn={pub_sync_fns}, try_controller={wrapped}"
            ));
        }
    }

    let mut service_files = Vec::new();
    collect_rs_files(&src.join("services"), &mut service_files);
    for file in service_files {
        let rel = file
            .strip_prefix(&src)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        if rel.ends_with("/mod.rs") || rel.contains("/dtos/") {
            continue;
        }
        let content = fs::read_to_string(&file).expect("read service");
        let pub_async_fns = content
            .lines()
            .filter(|l| l.trim_start().starts_with("pub async fn "))
            .count();
        let pub_sync_fns = content
            .lines()
            .filter(|l| l.trim_start().starts_with("pub fn "))
            .count();
        let wrapped = content.matches("try_service(").count();
        if pub_sync_fns > 0 || pub_async_fns == 0 || wrapped != pub_async_fns {
            violations.push(format!(
                "{rel}: pub_async_fn={pub_async_fns}, pub_sync_fn={pub_sync_fns}, try_service={wrapped}"
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "Missing try_controller/try_service boundaries:\n{}",
        violations.join("\n")
    );
}

#[test]
fn vietnam_utc_plus_7_day_bounds_and_request_id_sanitization() {
    let utc_dt = Utc.with_ymd_and_hms(2026, 12, 16, 18, 30, 0).unwrap();
    // 18:30 UTC is 01:30 next day in UTC+7
    assert_eq!(
        to_vn_date(utc_dt),
        NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
    );

    let day = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
    let (start, end) = vn_day_utc_bounds(day);
    assert_eq!(start, Utc.with_ymd_and_hms(2026, 12, 15, 17, 0, 0).unwrap());
    assert_eq!(end, Utc.with_ymd_and_hms(2026, 12, 16, 17, 0, 0).unwrap());

    assert_eq!(
        sanitize_or_generate_request_id(Some("req-abc_123.45")),
        "req-abc_123.45"
    );
    let generated = sanitize_or_generate_request_id(Some("bad header\r\n"));
    assert_eq!(generated.len(), 36);
}

#[test]
fn validate_request_trait_works() {
    struct Sample {
        name: String,
    }
    impl ValidateRequest for Sample {
        fn validate(&mut self) -> Result<(), Vec<FieldError>> {
            self.name = self.name.trim().to_string();
            if self.name.is_empty() {
                return Err(vec![FieldError::new("name", "required")]);
            }
            Ok(())
        }
    }

    let mut ok_req = Sample {
        name: "  Primera  ".to_string(),
    };
    assert!(ok_req.validate().is_ok());
    assert_eq!(ok_req.name, "Primera");

    let mut bad_req = Sample {
        name: "   ".to_string(),
    };
    let errs = bad_req.validate().unwrap_err();
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].field, "name");
}
