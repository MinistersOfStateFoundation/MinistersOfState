#![forbid(unsafe_code)]

use crate::factions::IdeologyVector;
use mos_core::{Locale, LocalizedText};
use serde::{Deserialize, Serialize};

/// A scripted legislative bill or executive dossier appearing in the 20-quarter campaign.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BillTemplate {
    pub id: String,
    pub quarter: u8,
    pub title: LocalizedText,
    pub summary: LocalizedText,
    pub ideology: IdeologyVector,
    pub can_attempt_money_bill: bool,
    pub civic_concept_slug: String,
    pub fiscal_cost_lakh_cr: f64,
    pub cess_delta_pct: f64,
    pub institutional_trust_delta: f64,
    pub federal_friction_delta: f64,
    pub cohesion_delta: f64,
    pub hdi_delta: f64,
}

/// One quarterly crisis / dossier decision entry in the 20-quarter campaign deck.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuarterDossier {
    pub quarter: u8,
    pub code: String,
    pub title: LocalizedText,
    pub briefing: LocalizedText,
    pub lead_persona_id: String,
    pub affected_state_id: Option<String>,
    pub civic_concept_slug: String,
    pub sreyas_label: LocalizedText,
    pub preyas_label: LocalizedText,
    pub requires_dual_key: bool,
}

/// Canonical list of all trilingual UI string keys audited across `EN`, `ML`, and `HI`.
pub const ALL_UI_LABEL_KEYS: &[&str] = &[
    "game_title",
    "tagline",
    "enact_policy",
    "end_quarter",
    "open_codex",
    "launch_rashtreeya",
    "verify_save",
    "audio_on",
    "audio_muted",
    "contrast_standard",
    "contrast_high",
    "nav_hub",
    "nav_gazette",
    "nav_federal_map",
    "nav_parliament",
    "nav_hearing",
    "nav_codex",
    "nav_ddf",
    "nav_settings",
    "welcome_title",
    "backup_step_title",
    "whats_new_title",
    "settings_header",
    "gazette_monitor",
    "dual_key_unlocked",
    "dual_key_locked",
    "urgent_dossier",
    "dossier_resolved",
    "sreyas_prefix",
    "preyas_prefix",
    "publish_raw_stats",
    "listening_yatra",
    "cut_fuel_excise",
    "raise_fuel_excise",
    "macro_fiscal_rail",
    "kpi_gdp_growth",
    "kpi_debt_gdp",
    "kpi_cess_share",
    "kpi_retail_petrol",
    "kpi_interest_rev",
    "kpi_inst_trust",
    "kpi_fed_friction",
    "kpi_data_cred",
    "kpi_coalition_seats",
    "kpi_court_risk",
    "kpi_receipts",
    "federal_map_header",
    "fc_sliders_header",
    "parliament_header",
    "route_ordinary",
    "route_money_bill",
    "call_division_vote",
    "hearing_header",
    "test_firewall_btn",
    "composer_header",
    "deliver_custom_stmt",
    "clear_draft",
    "codex_header",
    "firewall_banner",
    "ddf_header",
    "advance_pillar_btn",
    "settings_hint",
];

/// Trilingual UI strings for 100% of vertical-slice & Phase 3 HUD chrome (`EN`, `ML`, `HI`).
pub fn ui_label(key: &str, locale: Locale) -> &'static str {
    match (key, locale) {
        ("game_title", Locale::En) => "MINISTERS OF STATE",
        ("game_title", Locale::Ml) => "മിനിസ്റ്റേഴ്സ് ഓഫ് സ്റ്റേറ്റ്",
        ("game_title", Locale::Hi) => "मिनिस्टर्स ऑफ स्टेट",

        ("tagline", Locale::En) => "From Ward Sabha to Cabinet Room — Govern a Billion Contradictions.",
        ("tagline", Locale::Ml) => "വാർഡ് സഭ മുതൽ കാബിനറ്റ് മുറി വരെ — ഒരു ബില്യൺ വൈരുദ്ധ്യങ്ങളെ ഭരിക്കുക.",
        ("tagline", Locale::Hi) => "वार्ड सभा से कैबिनेट कक्ष तक — एक अरब अंतर्विरोधों का शासन करें।",

        ("enact_policy", Locale::En) => "Enact Policy · 1 AP",
        ("enact_policy", Locale::Ml) => "നയം പാസാക്കുക · 1 AP",
        ("enact_policy", Locale::Hi) => "नीति पारित करें · 1 AP",

        ("end_quarter", Locale::En) => "End Quarter ->",
        ("end_quarter", Locale::Ml) => "പാദം പൂർത്തിയാക്കുക ->",
        ("end_quarter", Locale::Hi) => "तिमाही समाप्त करें ->",

        ("open_codex", Locale::En) => "Rashtreeya Codex [->]",
        ("open_codex", Locale::Ml) => "രാഷ്ട്രീയ കോഡെക്സ് [->]",
        ("open_codex", Locale::Hi) => "राष्ट्रीय कोडेक्स [->]",

        ("launch_rashtreeya", Locale::En) => "Open in Rashtreeya (Read-Only) [->]",
        ("launch_rashtreeya", Locale::Ml) => "രാഷ്ട്രീയയിൽ തുറക്കുക (വായന മാത്രം) [->]",
        ("launch_rashtreeya", Locale::Hi) => "राष्ट्रीय में खोलें (केवल पठन) [->]",

        ("verify_save", Locale::En) => "Verify Save CRC-32",
        ("verify_save", Locale::Ml) => "സേവ് CRC-32 പരിശോധിക്കുക",
        ("verify_save", Locale::Hi) => "सेव CRC-32 सत्यापित करें",

        ("audio_on", Locale::En) => "SFX: ON",
        ("audio_on", Locale::Ml) => "ശബ്ദം: ഓൺ",
        ("audio_on", Locale::Hi) => "ध्वनि: चालू",

        ("audio_muted", Locale::En) => "SFX: MUTED",
        ("audio_muted", Locale::Ml) => "ശബ്ദം: നിശബ്ദം",
        ("audio_muted", Locale::Hi) => "ध्वनि: बंद",

        ("contrast_standard", Locale::En) => "WCAG AA",
        ("contrast_standard", Locale::Ml) => "ദൃശ്യതീവ്രത: AA",
        ("contrast_standard", Locale::Hi) => "कंट्रास्ट: AA",

        ("contrast_high", Locale::En) => "WCAG AAA+",
        ("contrast_high", Locale::Ml) => "ഉയർന്ന ദൃശ്യതീവ്രത: AAA+",
        ("contrast_high", Locale::Hi) => "उच्च कंट्रास्ट: AAA+",

        ("nav_hub", Locale::En) => "G01 Hub",
        ("nav_hub", Locale::Ml) => "G01 ഹബ്",
        ("nav_hub", Locale::Hi) => "G01 हब",

        ("nav_gazette", Locale::En) => "G02/03 Gazette",
        ("nav_gazette", Locale::Ml) => "G02/03 ഗസറ്റ്",
        ("nav_gazette", Locale::Hi) => "G02/03 राजपत्र",

        ("nav_federal_map", Locale::En) => "G04 Federal Map",
        ("nav_federal_map", Locale::Ml) => "G04 ഫെഡറൽ മാപ്പ്",
        ("nav_federal_map", Locale::Hi) => "G04 संघीय मानचित्र",

        ("nav_parliament", Locale::En) => "G05 Parliament",
        ("nav_parliament", Locale::Ml) => "G05 പാർലമെന്റ്",
        ("nav_parliament", Locale::Hi) => "G05 संसद",

        ("nav_hearing", Locale::En) => "G06 AI Hearing",
        ("nav_hearing", Locale::Ml) => "G06 കാബിനറ്റ് ഹിയറിംഗ്",
        ("nav_hearing", Locale::Hi) => "G06 एआई सुनवाई",

        ("nav_codex", Locale::En) => "G07 Codex",
        ("nav_codex", Locale::Ml) => "G07 കോഡെക്സ്",
        ("nav_codex", Locale::Hi) => "G07 कोडेक्स",

        ("nav_ddf", Locale::En) => "G08 Party DDF",
        ("nav_ddf", Locale::Ml) => "G08 പാർട്ടി DDF",
        ("nav_ddf", Locale::Hi) => "G08 पार्टी DDF",

        ("nav_settings", Locale::En) => "G09 Settings",
        ("nav_settings", Locale::Ml) => "G09 ക്രമീകരണങ്ങൾ",
        ("nav_settings", Locale::Hi) => "G09 सेटिंग्स",

        ("welcome_title", Locale::En) => "Welcome to Ministers of State",
        ("welcome_title", Locale::Ml) => "മിനിസ്റ്റേഴ്സ് ഓഫ് സ്റ്റേറ്റിലേക്ക് സ്വാഗതം",
        ("welcome_title", Locale::Hi) => "मिनिस्टर्स ऑफ स्टेट में स्वागत है",

        ("backup_step_title", Locale::En) => "Choose Encrypted Savegame Backup",
        ("backup_step_title", Locale::Ml) => "എൻക്രിപ്റ്റ് ചെയ്ത സേവ് ബാക്കപ്പ് തിരഞ്ഞെടുക്കുക",
        ("backup_step_title", Locale::Hi) => "एन्क्रिप्टेड सेवगेम बैकअप चुनें",

        ("whats_new_title", Locale::En) => "What's New in Ministers of State v0.2.0",
        ("whats_new_title", Locale::Ml) => "മിനിസ്റ്റേഴ്സ് ഓഫ് സ്റ്റേറ്റ് v0.2.0-ലെ പുതിയ സവിശേഷതകൾ",
        ("whats_new_title", Locale::Hi) => "मिनिस्टर्स ऑफ स्टेट v0.2.0 में नया क्या है",

        ("settings_header", Locale::En) => "SETTINGS, CNSA 2.0 SAVE BACKUPS & CHARTER",
        ("settings_header", Locale::Ml) => "ക്രമീകരണങ്ങൾ, CNSA 2.0 സേവ് ബാക്കപ്പുകളും ചാർട്ടറും",
        ("settings_header", Locale::Hi) => "सेटिंग्स, CNSA 2.0 सेव बैकअप एवं चार्टर",

        ("gazette_monitor", Locale::En) => "MORNING GAZETTE MONITOR",
        ("gazette_monitor", Locale::Ml) => "പ്രഭാത ഗസറ്റ് നിരീക്ഷണം",
        ("gazette_monitor", Locale::Hi) => "प्रातःकालीन राजपत्र मॉनिटर",

        ("dual_key_unlocked", Locale::En) => "DUAL-KEY CONCURRENCE: UNLOCKED (DEVIKA MENON CONCURS)",
        ("dual_key_unlocked", Locale::Ml) => "ഡ്യുവൽ-കീ അനുമതി: ലഭ്യമാണ് (ദേവിക മേനോൻ സമ്മതിച്ചു)",
        ("dual_key_unlocked", Locale::Hi) => "डुअल-की सहमति: खुली है (देविका मेनन सहमत)",

        ("dual_key_locked", Locale::En) => "DUAL-KEY CONCURRENCE: LOCKED (NEED TRUST >= 55 OR MANDATE OVERRIDE)",
        ("dual_key_locked", Locale::Ml) => "ഡ്യുവൽ-കീ അനുമതി: തടഞ്ഞിരിക്കുന്നു (വിശ്വാസം >= 55 വേണം)",
        ("dual_key_locked", Locale::Hi) => "डुअल-की सहमति: अवरुद्ध (विश्वास >= 55 आवश्यक)",

        ("urgent_dossier", Locale::En) => "URGENT DOSSIER",
        ("urgent_dossier", Locale::Ml) => "അടിയന്തര ഫയൽ",
        ("urgent_dossier", Locale::Hi) => "अत्यावश्यक फाइल",

        ("dossier_resolved", Locale::En) => "Q-DOSSIER RESOLVED · VERIFIED [T] RECEIPT LOGGED TO MEMKERNEL",
        ("dossier_resolved", Locale::Ml) => "പാദ ഫയൽ തീർപ്പാക്കി · [T] രസീത് മെംകേണലിൽ രേഖപ്പെടുത്തി",
        ("dossier_resolved", Locale::Hi) => "तिमाही फाइल निस्तारित · [T] रसीद मेमकर्नेल में दर्ज",

        ("sreyas_prefix", Locale::En) => "SREYAS",
        ("sreyas_prefix", Locale::Ml) => "ശ്രേയസ്സ്",
        ("sreyas_prefix", Locale::Hi) => "श्रेयस",

        ("preyas_prefix", Locale::En) => "PREYAS",
        ("preyas_prefix", Locale::Ml) => "പ്രേയസ്സ്",
        ("preyas_prefix", Locale::Hi) => "प्रेयस",

        ("publish_raw_stats", Locale::En) => "Publish Raw Stats · 1 AP",
        ("publish_raw_stats", Locale::Ml) => "യഥാർത്ഥ കണക്കുകൾ പ്രസിദ്ധീകരിക്കുക · 1 AP",
        ("publish_raw_stats", Locale::Hi) => "मूल आंकड़े प्रकाशित करें · 1 AP",

        ("listening_yatra", Locale::En) => "Listening Yatra · 1 AP",
        ("listening_yatra", Locale::Ml) => "ജനസമ്പർക്ക യാത്ര · 1 AP",
        ("listening_yatra", Locale::Hi) => "जन-संवाद यात्रा · 1 AP",

        ("cut_fuel_excise", Locale::En) => "Cut Fuel Excise -Rs2 · 1 AP",
        ("cut_fuel_excise", Locale::Ml) => "ഇന്ധന എക്സൈസ് കുറയ്ക്കുക -₹2 · 1 AP",
        ("cut_fuel_excise", Locale::Hi) => "ईंधन शुल्क घटाएँ -₹2 · 1 AP",

        ("raise_fuel_excise", Locale::En) => "Raise Fuel Excise +Rs2 · 1 AP",
        ("raise_fuel_excise", Locale::Ml) => "ഇന്ധന എക്സൈസ് കൂട്ടുക +₹2 · 1 AP",
        ("raise_fuel_excise", Locale::Hi) => "ईंधन शुल्क बढ़ाएँ +₹2 · 1 AP",

        ("macro_fiscal_rail", Locale::En) => "UNION MACRO-FISCAL & TRUST RAIL",
        ("macro_fiscal_rail", Locale::Ml) => "കേന്ദ്ര ധനകാര്യവും വിശ്വാസ സൂചികയും",
        ("macro_fiscal_rail", Locale::Hi) => "संघीय राजकोषीय एवं विश्वास सूचकांक",

        ("kpi_gdp_growth", Locale::En) => "GDP Growth",
        ("kpi_gdp_growth", Locale::Ml) => "ജി.ഡി.പി വളർച്ച",
        ("kpi_gdp_growth", Locale::Hi) => "जीडीपी वृद्धि",

        ("kpi_debt_gdp", Locale::En) => "Union Debt / GDP",
        ("kpi_debt_gdp", Locale::Ml) => "കേന്ദ്ര കടം / ജി.ഡി.പി",
        ("kpi_debt_gdp", Locale::Hi) => "केंद्रीय ऋण / जीडीपी",

        ("kpi_cess_share", Locale::En) => "Non-Shareable Cess",
        ("kpi_cess_share", Locale::Ml) => "പങ്കിടാത്ത കേന്ദ്ര സെസ്",
        ("kpi_cess_share", Locale::Hi) => "गैर-साझा उपकर",

        ("kpi_retail_petrol", Locale::En) => "Retail Petrol",
        ("kpi_retail_petrol", Locale::Ml) => "പെട്രോൾ ചില്ലറ വില",
        ("kpi_retail_petrol", Locale::Hi) => "खुदरा पेट्रोल मूल्य",

        ("kpi_interest_rev", Locale::En) => "Interest / Revenue",
        ("kpi_interest_rev", Locale::Ml) => "പലിശ / വരുമാനം",
        ("kpi_interest_rev", Locale::Hi) => "ब्याज / राजस्व",

        ("kpi_inst_trust", Locale::En) => "Institutional Trust",
        ("kpi_inst_trust", Locale::Ml) => "സ്ഥാപന വിശ്വാസം",
        ("kpi_inst_trust", Locale::Hi) => "संस्थागत विश्वास",

        ("kpi_fed_friction", Locale::En) => "Federal Friction",
        ("kpi_fed_friction", Locale::Ml) => "ഫെഡറൽ സംഘർഷം",
        ("kpi_fed_friction", Locale::Hi) => "संघीय तनाव",

        ("kpi_data_cred", Locale::En) => "Data Credibility",
        ("kpi_data_cred", Locale::Ml) => "ഡാറ്റാ വിശ്വാസ്യത",
        ("kpi_data_cred", Locale::Hi) => "डेटा विश्वसनीयता",

        ("kpi_coalition_seats", Locale::En) => "Coalition Seats",
        ("kpi_coalition_seats", Locale::Ml) => "സഖ്യകക്ഷി സീറ്റുകൾ",
        ("kpi_coalition_seats", Locale::Hi) => "गठबंधन सीटें",

        ("kpi_court_risk", Locale::En) => "Court Challenge Risk",
        ("kpi_court_risk", Locale::Ml) => "കോടതി വെല്ലുവിളി സാധ്യത",
        ("kpi_court_risk", Locale::Hi) => "न्यायालय चुनौती जोखिम",

        ("kpi_receipts", Locale::En) => "Verified [T] Receipts",
        ("kpi_receipts", Locale::Ml) => "സ്ഥിരീകരിച്ച [T] രസീതുകൾ",
        ("kpi_receipts", Locale::Hi) => "सत्यापित [T] रसीदें",

        ("federal_map_header", Locale::En) => "16TH FINANCE COMMISSION HORIZONTAL DEVOLUTION & 8 STATES + INDRAPRASTHA NCT",
        ("federal_map_header", Locale::Ml) => "16-ാം ധനകാര്യ കമ്മീഷൻ വിഹിത വിഭജനവും 8 സംസ്ഥാനങ്ങളും ഇന്ദ്രപ്രസ്ഥ എൻ.സി.ടിയും",
        ("federal_map_header", Locale::Hi) => "16वां वित्त आयोग क्षैतिज हस्तांतरण एवं 8 राज्य + इंद्रप्रस्थ एनसीटी",

        ("fc_sliders_header", Locale::En) => "16TH FINANCE COMMISSION FORMULA SLIDERS (SUM = 100.0% · REBALANCES INCOME DISTANCE · 1 AP)",
        ("fc_sliders_header", Locale::Ml) => "16-ാം ധനകാര്യ കമ്മീഷൻ മാനദണ്ഡ സ്ലൈഡറുകൾ (ആകെ 100.0% · വരുമാന അന്തരം ക്രമീകരിക്കുന്നു · 1 AP)",
        ("fc_sliders_header", Locale::Hi) => "16वां वित्त आयोग सूत्र स्लाइडर (कुल 100.0% · आय अंतर पुनर्संतुलन · 1 AP)",

        ("parliament_header", Locale::En) => "PARLIAMENT FLOOR · 540-SEAT JAN SABHA & 240-SEAT RAJYA PARISHAD",
        ("parliament_header", Locale::Ml) => "പാർലമെന്റ് സഭ · 540 സീറ്റ് ജനസഭ & 240 സീറ്റ് രാജ്യ പരിഷത്ത്",
        ("parliament_header", Locale::Hi) => "संसद पटल · 540 सीट जन सभा एवं 240 सीट राज्य परिषद",

        ("route_ordinary", Locale::En) => "Route A: Ordinary Constitutional Bill (JS + RP)",
        ("route_ordinary", Locale::Ml) => "മാർഗ്ഗം A: സാധാരണ ഭരണഘടനാ ബിൽ (ജനസഭ + രാജ്യ പരിഷത്ത്)",
        ("route_ordinary", Locale::Hi) => "मार्ग A: साधारण संवैधानिक विधेयक (जन सभा + राज्य परिषद)",

        ("route_money_bill", Locale::En) => "Route B: Contested Money Bill (Art. 110 · Bypass RP · +12 Court Risk)",
        ("route_money_bill", Locale::Ml) => "മാർഗ്ഗം B: വിവാദ ധനബിൽ (ആർട്ടിക്കിൾ 110 · +12 കോടതി അപകടം)",
        ("route_money_bill", Locale::Hi) => "मार्ग B: विवादित धन विधेयक (अनुच्छेद 110 · +12 न्यायालय जोखिम)",

        ("call_division_vote", Locale::En) => "Call Division Vote · 1 AP",
        ("call_division_vote", Locale::Ml) => "സഭയിൽ വോട്ടെടുപ്പ് നടത്തുക · 1 AP",
        ("call_division_vote", Locale::Hi) => "मत-विभाजन कराएँ · 1 AP",

        ("hearing_header", Locale::En) => "AI CABINET HEARING · NATIVE AVA CORE + 64 KiB MEMKERNEL (U > T > A)",
        ("hearing_header", Locale::Ml) => "എ.ഐ കാബിനറ്റ് ഹിയറിംഗ് · നേറ്റീവ് അവ കോർ + 64 KiB മെംകേണൽ (U > T > A)",
        ("hearing_header", Locale::Hi) => "एआई कैबिनेट सुनवाई · नेटिव अवा कोर + 64 KiB मेमकर्नेल (U > T > A)",

        ("test_firewall_btn", Locale::En) => "Test [A]->[U] Firewall Block",
        ("test_firewall_btn", Locale::Ml) => "[A]->[U] ഫയർവാൾ പരിശോധിക്കുക",
        ("test_firewall_btn", Locale::Hi) => "[A]->[U] फ़ायरवॉल जांचें",

        ("composer_header", Locale::En) => "FREE-TEXT HEARING COMPOSER & LIVE 5-AXIS BOUNDED RUBRIC PREVIEW (d1-omni-2b /v1/systemone)",
        ("composer_header", Locale::Ml) => "മന്ത്രിതല പ്രസ്താവനയും 5-അക്ഷ റൂബ്രിക് വിലയിരുത്തലും (d1-omni-2b /v1/systemone)",
        ("composer_header", Locale::Hi) => "मंत्रिस्तरीय वक्तव्य एवं 5-अक्षीय रूब्रिक पूर्वावलोकन (d1-omni-2b /v1/systemone)",

        ("deliver_custom_stmt", Locale::En) => "Deliver Custom Statement · 1 AP",
        ("deliver_custom_stmt", Locale::Ml) => "പ്രസ്താവന അവതരിപ്പിക്കുക · 1 AP",
        ("deliver_custom_stmt", Locale::Hi) => "वक्तव्य प्रस्तुत करें · 1 AP",

        ("clear_draft", Locale::En) => "Clear Draft",
        ("clear_draft", Locale::Ml) => "കരട് മായ്ക്കുക",
        ("clear_draft", Locale::Hi) => "मसौदा साफ़ करें",

        ("codex_header", Locale::En) => "RASHTREEYA CIVIC CODEX · 16 CANONICAL Innvt.CivicConcepts.v1 ARTICLES",
        ("codex_header", Locale::Ml) => "രാഷ്ട്രീയ സിവിക് കോഡെക്സ് · 16 ഭരണഘടനാ ആശയങ്ങൾ (Innvt.CivicConcepts.v1)",
        ("codex_header", Locale::Hi) => "राष्ट्रीय नागरिक कोडेक्स · 16 संवैधानिक अवधारणाएँ (Innvt.CivicConcepts.v1)",

        ("firewall_banner", Locale::En) => "ONE-WAY EPISTEMIC FIREWALL VERIFIED · RASHTREEYA [T] -> MINISTERS OF STATE (0 WRITE-BACK)",
        ("firewall_banner", Locale::Ml) => "ഏകദിശാ ഫയർവാൾ സ്ഥിരീകരിച്ചു · രാഷ്ട്രീയ [T] -> മിനിസ്റ്റേഴ്സ് ഓഫ് സ്റ്റേറ്റ് (തിരിച്ചെഴുത്ത് ഇല്ല)",
        ("firewall_banner", Locale::Hi) => "एकतरफा ज्ञान फ़ायरवॉल सत्यापित · राष्ट्रीय [T] -> मिनिस्टर्स ऑफ स्टेट (0 राइट-बैक)",

        ("ddf_header", Locale::En) => "6-PILLAR DEMOCRATIC DECENTRALISATION FRAMEWORK (DDF v1.0) & MERIT SCORECARD",
        ("ddf_header", Locale::Ml) => "6-സ്തംഭ ജനാധിപത്യ വികേന്ദ്രീകരണ ചട്ടക്കൂടും (DDF v1.0) മെറിറ്റ് സ്കോർകാർഡും",
        ("ddf_header", Locale::Hi) => "6-स्तंभ लोकतांत्रिक विकेंद्रीकरण ढांचा (DDF v1.0) एवं मेरिट स्कोरकार्ड",

        ("advance_pillar_btn", Locale::En) => "Advance Pillar Reform · 1 AP",
        ("advance_pillar_btn", Locale::Ml) => "സ്തംഭ പരിഷ്കരണം മുന്നോട്ട് നയിക്കുക · 1 AP",
        ("advance_pillar_btn", Locale::Hi) => "स्तंभ सुधार आगे बढ़ाएँ · 1 AP",

        ("settings_hint", Locale::En) => "Keys: 1-8 Tabs · Left/Right Cycle · T Theme · L EN/ML/HI · M Audio · H High-Contrast · R Rashtreeya · S Save · Gamepad L1/R1/A/X/Y",
        ("settings_hint", Locale::Ml) => "കീകൾ: 1-8 ടാബ് · T തീം · L ഭാഷ · M ശബ്ദം · H ദൃശ്യതീവ്രത · R രാഷ്ട്രീയ · S സേവ് · ഗെയിംപാഡ് L1/R1/A/X/Y",
        ("settings_hint", Locale::Hi) => "कुंजियाँ: 1-8 टैब · T थीम · L भाषा · M ध्वनि · H कंट्रास्ट · R राष्ट्रीय · S सेव · गेमपैड L1/R1/A/X/Y",

        _ => "Ministers of State",
    }
}

/// Returns the core legislative bills for the vertical slice and 20-quarter campaign.
pub fn campaign_bills() -> Vec<BillTemplate> {
    vec![
        BillTemplate {
            id: "BILL-42".into(),
            quarter: 6,
            title: LocalizedText::new(
                "Federal GST & Cess Equalization Amendment Bill",
                "ഫെഡറൽ ജി.എസ്.ടി & സെസ് സമീകരണ ഭേദഗതി ബിൽ",
                "संघीय जीएसटी एवं उपकर समानीकरण संशोधन विधेयक",
            ),
            summary: LocalizedText::new(
                "Caps non-shareable Union cesses at 10% of gross tax revenue and folds excess collections back into the Article 270 divisible pool shared with all 8 States.",
                "കേന്ദ്ര സെസ് 10% ആയി പരിമിതപ്പെടുത്തി അധിക വരുമാനം 8 സംസ്ഥാനങ്ങളുമായി പങ്കിടുന്ന ആർട്ടിക്കിൾ 270 നികുതി ശേഖരത്തിലേക്ക് തിരികെ നൽകുന്നു.",
                "गैर-साझा संघीय उपकर को 10% पर सीमित करता है और अतिरिक्त राजस्व को सभी 8 राज्यों के साथ अनुच्छेद 270 विभाज्य पूल में जोड़ता है।",
            ),
            ideology: IdeologyVector {
                fiscal_welfare: 0.35,
                federal_autonomy: 0.80,
                market_openness: 0.25,
                institutional_checks: 0.75,
            },
            can_attempt_money_bill: true,
            civic_concept_slug: "money-bill-vs-ordinary-bill".into(),
            fiscal_cost_lakh_cr: 0.38,
            cess_delta_pct: -6.0,
            institutional_trust_delta: 6.0,
            federal_friction_delta: -12.0,
            cohesion_delta: 4.5,
            hdi_delta: 0.004,
        },
        BillTemplate {
            id: "BILL-19".into(),
            quarter: 3,
            title: LocalizedText::new(
                "Open Statistical Commission & Employment Audit Act",
                "ഓപ്പൺ സ്റ്റാറ്റിസ്റ്റിക്കൽ കമ്മീഷൻ & തൊഴിൽ ഓഡിറ്റ് നിയമം",
                "स्वतंत्र सांख्यिकी आयोग एवं रोजगार ऑडिट अधिनियम",
            ),
            summary: LocalizedText::new(
                "Grants statutory independence to quarterly labor and GDP surveys so neither Union nor State cabinets can delay inconvenient releases.",
                "ത്രൈമാസ തൊഴിൽ, ജിഡിപി സർവേകൾക്ക് നിയമപരമായ സ്വയംഭരണം നൽകി ഡാറ്റാ പ്രസിദ്ധീകരണം സുതാര്യമാക്കുന്നു.",
                "त्रैमासिक रोजगार और जीडीपी सर्वेक्षणों को वैधानिक स्वतंत्रता प्रदान करता है ताकि कोई सरकार रिपोर्ट न रोक सके।",
            ),
            ideology: IdeologyVector {
                fiscal_welfare: 0.20,
                federal_autonomy: 0.40,
                market_openness: 0.30,
                institutional_checks: 0.95,
            },
            can_attempt_money_bill: false,
            civic_concept_slug: "right-to-information-transparency".into(),
            fiscal_cost_lakh_cr: 0.04,
            cess_delta_pct: 0.0,
            institutional_trust_delta: 9.0,
            federal_friction_delta: -3.0,
            cohesion_delta: 3.0,
            hdi_delta: 0.002,
        },
        BillTemplate {
            id: "BILL-64".into(),
            quarter: 12,
            title: LocalizedText::new(
                "Cooperative Green Jobs & District Apprenticeship Mission Bill",
                "സഹകരണ ഹരിത തൊഴിൽ & ജില്ലാ അപ്രന്റിസ്ഷിപ്പ് മിഷൻ ബിൽ",
                "सहकारी हरित रोजगार एवं जिला प्रशिक्षुता मिशन विधेयक",
            ),
            summary: LocalizedText::new(
                "Co-funds state-led renewable grid and district technical apprenticeships through a transparent 60:40 Union-State FRBM-audited compact.",
                "സുതാര്യമായ 60:40 കേന്ദ്ര-സംസ്ഥാന കരാറിലൂടെ ഹരിത ഊർജവും ജില്ലാ നൈപുണ്യ പരിശീലനവും സംയുക്തമായി നടപ്പാക്കുന്നു.",
                "पारदर्शी 60:40 केंद्र-राज्य अनुबंध के माध्यम से नवीकरणीय ऊर्जा और जिला तकनीकी प्रशिक्षुता को सह-वित्तपोषित करता है।",
            ),
            ideology: IdeologyVector {
                fiscal_welfare: 0.65,
                federal_autonomy: 0.55,
                market_openness: 0.35,
                institutional_checks: 0.60,
            },
            can_attempt_money_bill: true,
            civic_concept_slug: "frbm-fiscal-deficit-and-debt-to-gsdp".into(),
            fiscal_cost_lakh_cr: 0.65,
            cess_delta_pct: 0.0,
            institutional_trust_delta: 3.0,
            federal_friction_delta: -4.0,
            cohesion_delta: 6.5,
            hdi_delta: 0.009,
        },
    ]
}

struct TrilingualDossierSeed {
    code: &'static str,
    title: (&'static str, &'static str, &'static str),
    briefing: (&'static str, &'static str, &'static str),
    lead_persona_id: &'static str,
    affected_state_id: Option<&'static str>,
    civic_concept_slug: &'static str,
    sreyas: (&'static str, &'static str, &'static str),
    preyas: (&'static str, &'static str, &'static str),
    requires_dual_key: bool,
}

/// Returns the complete 20-quarter trilingual (`EN` + `ML` + `HI`) campaign dossier deck (`Q1`–`Q20`).
pub fn campaign_dossiers_20q() -> Vec<QuarterDossier> {
    let entries: &[TrilingualDossierSeed] = &[
        TrilingualDossierSeed {
            code: "WRD-101",
            title: (
                "Grama Sabha Water Budget & Flyover RTI",
                "ഗ്രാമസഭാ ജലബജറ്റും മേൽപ്പാലം വിവരാവകാശ അപേക്ഷയും",
                "ग्राम सभा जल बजट एवं फ्लाईओवर आरटीआई मामला",
            ),
            briefing: (
                "Local residents file an RTI exposing cracked overpass concrete before monsoon.",
                "മഴക്കാലത്തിന് മുമ്പ് മേൽപ്പാലത്തിലെ കോൺക്രീറ്റ് വിള്ളലുകൾ തുറന്നുകാട്ടി നാട്ടുകാർ വിവരാവകാശ അപേക്ഷ നൽകി.",
                "मानसून से पहले ओवरपास कंक्रीट में दरारों को उजागर करते हुए स्थानीय नागरिकों ने आरटीआई दायर की है।",
            ),
            lead_persona_id: "nikhil_mathew",
            affected_state_id: Some("ST-01"),
            civic_concept_slug: "grama-sabha-local-self-governance",
            sreyas: (
                "Publish full contractor audit & convene open Ward Sabha",
                "കരാറുകാരന്റെ പൂർണ്ണ ഓഡിറ്റ് പ്രസിദ്ധീകരിച്ച് തുറന്ന വാർഡ് സഭ വിളിക്കുക",
                "पूर्ण ठेकेदार ऑडिट प्रकाशित करें और खुली वार्ड सभा बुलाएँ",
            ),
            preyas: (
                "Quietly patch road & avoid embarrassing local bosses",
                "പ്രാദേശിക നേതാക്കളെ ബുദ്ധിമുട്ടിക്കാതെ റോഡ് രഹസ്യമായി നന്നാക്കുക",
                "स्थानीय नेताओं को बचाते हुए चुपचाप सड़क की मरम्मत कराएँ",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "OMOV-102",
            title: (
                "First OMOV Block Primary Challenge",
                "ആദ്യത്തെ ഒരാൾ-ഒരു-വോട്ട് (OMOV) ബ്ലോക്ക് പ്രൈമറി വെല്ലുവിളി",
                "प्रथम एक-सदस्य-एक-मत (OMOV) ब्लॉक प्राइमरी चुनौती",
            ),
            briefing: (
                "Entrenched district bosses attempt last-minute bogus enrollment before your primary.",
                "നിങ്ങളുടെ പ്രൈമറിക്ക് തൊട്ടുമുമ്പ് ജില്ലാ പ്രമാണിമാർ വ്യാജ അംഗത്വം ചേർക്കാൻ ശ്രമിക്കുന്നു.",
                "आपके प्राइमरी चुनाव से ठीक पहले जिला क्षत्रप फर्जी सदस्यता जोड़ने की कोशिश कर रहे हैं।",
            ),
            lead_persona_id: "justice_subramanian",
            affected_state_id: Some("ST-01"),
            civic_concept_slug: "internal-party-democracy-omov-recall",
            sreyas: (
                "Enforce 6-month cooling-off & paper ballot audit",
                "ആറുമാസത്തെ യോഗ്യതാ കാലാവധിയും പേപ്പർ ബാലറ്റ് ഓഡിറ്റും കർശനമാക്കുക",
                "6 महीने की पात्रता अवधि और पेपर बैलेट ऑडिट सख्ती से लागू करें",
            ),
            preyas: (
                "Cut a delegate compromise to secure quick nomination",
                "വേഗത്തിൽ സ്ഥാനാർത്ഥിത്വം നേടാൻ പ്രതിനിധികളുമായി ഒത്തുതീർപ്പ് ഉണ്ടാക്കുക",
                "शीघ्र नामांकन के लिए प्रतिनिधियों से बंद कमरे में समझौता करें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "FIN-203",
            title: (
                "Attached MoS Onboarding: Fuel Excise vs. Crude Drop",
                "അറ്റാച്ച്ഡ് സഹമന്ത്രി ചുമതല: ഇന്ധന എക്സൈസും അസംസ്കൃത എണ്ണവില ഇടിവും",
                "संलग्न राज्य मंत्री कार्यभार: ईंधन उत्पाद शुल्क बनाम कच्चे तेल में गिरावट",
            ),
            briefing: (
                "Global crude fell 28%; Treasury hawks propose raising petrol excise to narrow deficit.",
                "ആഗോള ക്രൂഡ് വില 28% ഇടിഞ്ഞു; കമ്മി കുറയ്ക്കാൻ പെട്രോൾ എക്സൈസ് കൂട്ടാൻ ധനമന്ത്രാലയം നിർദ്ദേശിക്കുന്നു.",
                "अंतरराष्ट्रीय कच्चा तेल 28% सस्ता हुआ; घाटा घटाने हेतु वित्त अधिकारी पेट्रोल शुल्क बढ़ाने का प्रस्ताव दे रहे हैं।",
            ),
            lead_persona_id: "devika_menon",
            affected_state_id: None,
            civic_concept_slug: "minister-of-state-independent-vs-attached",
            sreyas: (
                "Pass 60% crude relief to households to lift real wages",
                "യഥാർത്ഥ വേതനം ഉയർത്താൻ 60% വിലക്കുറവ് കുടുംബങ്ങൾക്ക് കൈമാറുക",
                "वास्तविक आय बढ़ाने के लिए 60% सस्ते तेल का लाभ परिवारों को दें",
            ),
            preyas: (
                "Capture full crude windfall via Rs 10/L excise hike",
                "ലിറ്ററിന് ₹10 എക്സൈസ് കൂട്ടി മുഴുവൻ ലാഭവും കേന്ദ്ര ഖജനാവിലേക്ക് എടുക്കുക",
                "₹10/लीटर शुल्क बढ़ाकर पूरा लाभ केंद्र के खजाने में रखें",
            ),
            requires_dual_key: true,
        },
        TrilingualDossierSeed {
            code: "FED-204",
            title: (
                "Early Monsoon Emergency & NDRF Release",
                "നേരത്തെയുള്ള മഴക്കെടുതിയും എൻ.ഡി.ആർ.എഫ് ധനസഹായ വിതരണവും",
                "अकाल मानसून आपदा एवं एनडीआरएफ राहत आवंटन",
            ),
            briefing: (
                "Coastal districts in Theeradesham face historic floods; relief files sit awaiting countersignature.",
                "തീരദേശത്തെ തീരജില്ലകളിൽ ചരിത്രപരമായ പ്രളയം; ദുരിതാശ്വാസ ഫയലുകൾ സംയുക്ത ഒപ്പിനായി കാത്തുകിടക്കുന്നു.",
                "तीरदेशम के तटीय जिलों में भीषण बाढ़ है; राहत फाइलें संयुक्त हस्ताक्षर के लिए रुकी हुई हैं।",
            ),
            lead_persona_id: "meera_nair",
            affected_state_id: Some("ST-01"),
            civic_concept_slug: "frbm-fiscal-deficit-and-debt-to-gsdp",
            sreyas: (
                "Fast-track audited NDRF grant with Dual-Key sign-off",
                "ഓഡിറ്റ് ചെയ്ത എൻ.ഡി.ആർ.എഫ് ഗ്രാന്റ് ഡ്യുവൽ-കീ അനുമതിയോടെ വേഗത്തിൽ അനുവദിക്കുക",
                "डुअल-की स्वीकृति के साथ ऑडिटेड एनडीआरएफ अनुदान तुरंत जारी करें",
            ),
            preyas: (
                "Delay release pending political credit branding",
                "രാഷ്ട്രീയ ക്രെഡിറ്റ് ബ്രാൻഡിംഗ് തീരുമാനമാകുന്നതുവരെ തുക വൈകിപ്പിക്കുക",
                "राजनीतिक श्रेय और ब्रांडिंग तय होने तक राहत राशि रोककर रखें",
            ),
            requires_dual_key: true,
        },
        TrilingualDossierSeed {
            code: "STA-205",
            title: (
                "Suppressed Youth Employment Survey Leak",
                "തടഞ്ഞുവെച്ച യുവജന തൊഴിൽ സർവേ ചോർച്ച",
                "रोकी गई युवा रोजगार सर्वेक्षण रिपोर्ट का लीक",
            ),
            briefing: (
                "Draft quarterly labor survey shows 18.4% urban youth unemployment ahead of state bypolls.",
                "ഉപതിരഞ്ഞെടുപ്പിന് മുമ്പ് നഗര യുവജന തൊഴിലില്ലായ്മ 18.4% ആണെന്ന് കരട് തൊഴിൽ സർവേ കാണിക്കുന്നു.",
                "उपचुनावों से पहले मसौदा श्रम सर्वेक्षण में शहरी युवा बेरोजगारी 18.4% दर्शाई गई है।",
            ),
            lead_persona_id: "priya_krishnan",
            affected_state_id: Some("UT-01"),
            civic_concept_slug: "right-to-information-transparency",
            sreyas: (
                "Publish raw survey transparently with skill-budget plan",
                "നൈപുണ്യ ബജറ്റ് പദ്ധതിയോടെ യഥാർത്ഥ സർവേ സുതാര്യമായി പ്രസിദ്ധീകരിക്കുക",
                "कौशल बजट योजना के साथ मूल सर्वेक्षण पारदर्शी रूप से प्रकाशित करें",
            ),
            preyas: (
                "Withhold report until after bypolls citing methodology review",
                "രീതിശാസ്ത്ര അവലോകനം പറഞ്ഞ് ഉപതിരഞ്ഞെടുപ്പ് വരെ റിപ്പോർട്ട് തടഞ്ഞുവെക്കുക",
                "पद्धति समीक्षा का हवाला देकर उपचुनाव के बाद तक रिपोर्ट रोकें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "FIN-206",
            title: (
                "Theeradesham Devolution Paradox & Borrowing Cap",
                "തീരദേശത്തിന്റെ വിഹിത വൈരുദ്ധ്യവും കടമെടുപ്പ് പരിധിയും",
                "तीरदेशम हस्तांतरण विरोधाभास एवं ऋण सीमा विवाद",
            ),
            briefing: (
                "CM Dr. Meera Nair petitions against FC share halving (3.87% to 1.925%) and Art. 293 KIIFB caps.",
                "ധനകാര്യ കമ്മീഷൻ വിഹിതം പകുതിയായതിനും (3.87% -> 1.925%) ആർട്ടിക്കിൾ 293 കടമെടുപ്പ് പരിധിക്കുമെതിരെ മുഖ്യമന്ത്രി ഡോ. മീര നായർ നിവേദനം നൽകി.",
                "वित्त आयोग हिस्सेदारी घटने (3.87% से 1.925%) और अनुच्छेद 293 ऋण सीमा के विरुद्ध मुख्यमंत्री डॉ. मीरा नायर ने याचिका दी है।",
            ),
            lead_persona_id: "meera_nair",
            affected_state_id: Some("ST-01"),
            civic_concept_slug: "finance-commission-horizontal-devolution",
            sreyas: (
                "Approve Rs 4,800 Cr audited grant + FC formula review",
                "₹4,800 കോടി ഓഡിറ്റഡ് ഗ്രാന്റും ധനകാര്യ കമ്മീഷൻ ഫോർമുല അവലോകനവും അംഗീകരിക്കുക",
                "₹4,800 करोड़ का ऑडिटेड अनुदान और वित्त आयोग सूत्र समीक्षा स्वीकृत करें",
            ),
            preyas: (
                "Hold borrowing cap & offer conditional Union scheme",
                "കടമെടുപ്പ് പരിധി നിലനിർത്തി നിബന്ധനകളോടെയുള്ള കേന്ദ്ര പദ്ധതി മാത്രം നൽകുക",
                "ऋण सीमा कठोर रखें और केवल सशर्त केंद्रीय योजना की पेशकश करें",
            ),
            requires_dual_key: true,
        },
        TrilingualDossierSeed {
            code: "PAR-207",
            title: (
                "Question Hour Storm Over Cess Share (18.3%)",
                "കേന്ദ്ര സെസ് വിഹിതത്തെക്കുറിച്ച് (18.3%) ചോദ്യോത്തര വേളയിൽ ബഹളം",
                "उपकर हिस्सेदारी (18.3%) पर प्रश्नकाल में हंगामा",
            ),
            briefing: (
                "Leader of Opposition Ananya Chatterjee tables CSA data on rising non-shareable Union cesses.",
                "സംസ്ഥാനങ്ങളുമായി പങ്കിടാത്ത കേന്ദ്ര സെസ് ഉയരുന്നതിന്റെ സി.എസ്.എ ഓഡിറ്റ് കണക്കുകൾ പ്രതിപക്ഷ നേതാവ് അനന്യ ചാറ്റർജി സഭയിൽ വെച്ചു.",
                "नेता प्रतिपक्ष अनन्या चटर्जी ने बढ़ते गैर-साझा संघीय उपकर पर सीएसए ऑडिट आंकड़े सदन में रखे हैं।",
            ),
            lead_persona_id: "ananya_chatterjee",
            affected_state_id: None,
            civic_concept_slug: "cesses-surcharges-vs-divisible-pool",
            sreyas: (
                "Table Cess Equalization Bill via Ordinary Bill route",
                "സാധാരണ ബിൽ മാർഗ്ഗത്തിലൂടെ സെസ് സമീകരണ ബിൽ പാർലമെന്റിൽ അവതരിപ്പിക്കുക",
                "साधारण विधेयक प्रक्रिया द्वारा उपकर समानीकरण विधेयक संसद में प्रस्तुत करें",
            ),
            preyas: (
                "Dismiss critique & route fiscal clauses via Money Bill",
                "വിമർശനം തള്ളി ധനബിൽ വഴി സാമ്പത്തിക വ്യവസ്ഥകൾ പാസാക്കുക",
                "आलोचना खारिज कर धन विधेयक के माध्यम से वित्तीय प्रावधान पारित कराएँ",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "PTY-208",
            title: (
                "Convergence Co-Presidency Standoff",
                "കൺവെർജൻസ് സഹ-അധ്യക്ഷ പദവിയിലെ തർക്കം",
                "कन्वर्जेंस सह-अध्यक्षता गतिरोध",
            ),
            briefing: (
                "Youth Co-President Zoya and Senior Co-President Verma deadlock over municipal ticket list.",
                "മുനിസിപ്പൽ സ്ഥാനാർത്ഥി പട്ടികയെച്ചൊല്ലി യുവജന സഹ-അധ്യക്ഷ സോയയും മുതിർന്ന സഹ-അധ്യക്ഷൻ വർമ്മയും തമ്മിൽ തർക്കം രൂക്ഷമായി.",
                "नगर निकाय टिकट सूची को लेकर युवा सह-अध्यक्ष ज़ोया और वरिष्ठ सह-अध्यक्ष वर्मा के बीच गतिरोध बन गया है।",
            ),
            lead_persona_id: "zoya_siddiqui",
            affected_state_id: Some("ST-04"),
            civic_concept_slug: "internal-party-democracy-omov-recall",
            sreyas: (
                "Apply Impact Merit Scorecard Green/Yellow/Red filter",
                "ഇംപാക്ട് മെറിറ്റ് സ്കോർകാർഡ് പച്ച/മഞ്ഞ/ചുവപ്പ് മാനദണ്ഡം നടപ്പാക്കുക",
                "इम्पैक्ट मेरिट स्कोरकार्ड के ग्रीन/येलो/रेड मानक लागू करें",
            ),
            preyas: (
                "Override Dual-Key via central high-command fiat",
                "കേന്ദ്ര ഹൈക്കമാൻഡ് ഉത്തരവിലൂടെ സംയുക്ത അനുമതി മറികടക്കുക",
                "केंद्रीय आलाकमान के आदेश से संयुक्त सहमति को दरकिनार करें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "CRB-209",
            title: (
                "Central Reserve Bank Surplus Transfer Demand",
                "കേന്ദ്ര റിസർവ് ബാങ്ക് മിച്ചനിധി കൈമാറ്റ ആവശ്യം",
                "केंद्रीय रिजर्व बैंक अधिशेष हस्तांतरण की मांग",
            ),
            briefing: (
                "Treasury faces tight cashflow; advisors urge invoking statutory directive over Central Bank reserves.",
                "ഖജനാവിൽ പണലഭ്യത കുറഞ്ഞു; കേന്ദ്ര ബാങ്കിന്റെ കരുതൽ നിധിയിൽ നിന്ന് തുക എടുക്കാൻ ഉപദേഷ്ടാക്കൾ നിർദ്ദേശിക്കുന്നു.",
                "राजकोष में नकदी की तंगी है; सलाहकार केंद्रीय बैंक के आरक्षित कोष से विशेष हस्तांतरण की मांग कर रहे हैं।",
            ),
            lead_persona_id: "devika_menon",
            affected_state_id: None,
            civic_concept_slug: "central-bank-autonomy-monetary-policy",
            sreyas: (
                "Respect Central Bank autonomy & cut unproductive subsidies",
                "കേന്ദ്ര ബാങ്ക് സ്വയംഭരണം മാനിച്ച് അനാവശ്യ സബ്സിഡികൾ വെട്ടിക്കുറയ്ക്കുക",
                "केंद्रीय बैंक की स्वायत्तता का सम्मान करें और अनुत्पादक सब्सिडी घटाएँ",
            ),
            preyas: (
                "Pressure Central Bank for extraordinary reserve transfer",
                "അസാധാരണ കരുതൽ നിധി കൈമാറ്റത്തിനായി കേന്ദ്ര ബാങ്കിനുമേൽ സമ്മർദ്ദം ചെലുത്തുക",
                "असाधारण आरक्षित हस्तांतरण हेतु केंद्रीय बैंक पर दबाव डालें",
            ),
            requires_dual_key: true,
        },
        TrilingualDossierSeed {
            code: "PRO-210",
            title: (
                "Mid-Term Cabinet Reshuffle: Independent Charge Test",
                "ഇടക്കാല മന്ത്രിസഭാ പുനഃസംഘടന: സ്വതന്ത്ര ചുമതലയ്ക്കുള്ള പരീക്ഷണം",
                "मध्यावधि मंत्रिमंडल फेरबदल: स्वतंत्र प्रभार की परीक्षा",
            ),
            briefing: (
                "Your performance across 8 quarters triggers Cabinet evaluation for Independent Charge.",
                "കഴിഞ്ഞ എട്ട് പാദങ്ങളിലെ നിങ്ങളുടെ പ്രവർത്തനം സ്വതന്ത്ര ചുമതലയുള്ള സഹമന്ത്രി പദവിക്കായുള്ള വിലയിരുത്തലിന് വഴിതുറന്നു.",
                "पिछली आठ तिमाहियों में आपके प्रदर्शन ने स्वतंत्र प्रभार हेतु कैबिनेट मूल्यांकन शुरू कर दिया है।",
            ),
            lead_persona_id: "kabir_kulkarni",
            affected_state_id: None,
            civic_concept_slug: "minister-of-state-independent-vs-attached",
            sreyas: (
                "Present audited outcome scorecard & accept Independent Charge",
                "ഓഡിറ്റ് ചെയ്ത ഫലപ്രാപ്തി സ്കോർകാർഡ് സമർപ്പിച്ച് സ്വതന്ത്ര ചുമതല ഏറ്റെടുക്കുക",
                "ऑडिटेड परिणाम स्कोरकार्ड प्रस्तुत कर स्वतंत्र प्रभार स्वीकार करें",
            ),
            preyas: (
                "Trade loyalist tickets for senior Cabinet patronage",
                "മുതിർന്ന മന്ത്രിമാരുടെ പിന്തുണയ്ക്കായി വിശ്വസ്തർക്ക് സീറ്റുകൾ വാഗ്ദാനം ചെയ്യുക",
                "वरिष्ठ कैबिनेट संरक्षण के बदले वफादारों को टिकट का सौदा करें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "AGR-311",
            title: (
                "Madhyavarta Farm MSP & Youth Apprenticeship Crisis",
                "മധ്യവർത്തയിലെ കാർഷിക താങ്ങുവിലയും യുവജന അപ്രന്റിസ്ഷിപ്പ് പ്രതിസന്ധിയും",
                "मध्यवर्त कृषि एमएसपी एवं युवा प्रशिक्षुता संकट",
            ),
            briefing: (
                "132-seat heartland faces farm price volatility and youth protests across 14 districts.",
                "132 സീറ്റുകളുള്ള മധ്യവർത്തയിലെ 14 ജില്ലകളിൽ കാർഷിക വിലയിടിവും യുവജന പ്രതിഷേധവും ശക്തമായി.",
                "132 सीटों वाले मध्यवर्त के 14 जिलों में फसल मूल्य अस्थिरता और युवा आंदोलन भड़क उठे हैं।",
            ),
            lead_persona_id: "raghavendra_singh",
            affected_state_id: Some("ST-03"),
            civic_concept_slug: "seventh-schedule-union-state-concurrent-lists",
            sreyas: (
                "Co-fund State MSP warehousing & district apprenticeships",
                "സംസ്ഥാന എം.എസ്.പി സംഭരണശാലകൾക്കും ജില്ലാ നൈപുണ്യ പരിശീലനത്തിനും സംയുക്ത ഫണ്ട് നൽകുക",
                "राज्य एमएसपी गोदामों और जिला प्रशिक्षुता कार्यक्रम का सह-वित्तपोषण करें",
            ),
            preyas: (
                "Pass unilateral Union farm ordinance bypassing States",
                "സംസ്ഥാനങ്ങളെ മറികടന്ന് ഏകപക്ഷീയമായ കേന്ദ്ര കാർഷിക ഓർഡിനൻസ് കൊണ്ടുവരിക",
                "राज्यों को दरकिनार कर एकतरफा केंद्रीय कृषि अध्यादेश जारी करें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "DBT-312",
            title: (
                "Panchabhumi 42% Debt-to-GSDP Bailout Request",
                "പഞ്ചഭൂമിയിലെ 42% കടം-ജി.എസ്.ഡി.പി അനുപാതവും സാമ്പത്തിക പാക്കേജ് അഭ്യർത്ഥനയും",
                "पंचभूमि 42% ऋण-जीएसडीपी अनुपात एवं वित्तीय सहायता अनुरोध",
            ),
            briefing: (
                "Northern Granary nears liquidity squeeze from untargeted power subsidies.",
                "നിയന്ത്രണമില്ലാത്ത വൈദ്യുതി സബ്സിഡികൾ കാരണം വടക്കൻ ധാന്യപ്പുര കടുത്ത സാമ്പത്തിക ഞെരുക്കത്തിലേക്ക് നീങ്ങുന്നു.",
                "अलक्षित बिजली सब्सिडी के कारण उत्तरी अन्न भंडार राज्य तरलता संकट के करीब पहुँच गया है।",
            ),
            lead_persona_id: "vikramaditya_rao",
            affected_state_id: Some("ST-07"),
            civic_concept_slug: "frbm-fiscal-deficit-and-debt-to-gsdp",
            sreyas: (
                "Offer structured FRBM transition grant tied to solar feeders",
                "സൗരോർജ്ജ ഫീഡറുകളുമായി ബന്ധിപ്പിച്ച ചിട്ടയായ എഫ്.ആർ.ബി.എം പരിവർത്തന ഗ്രാന്റ് നൽകുക",
                "सौर फीडरों से जुड़ा संरचित एफआरबीएम संक्रमण अनुदान प्रदान करें",
            ),
            preyas: (
                "Extend unconditional short-term bailout for coalition votes",
                "സഖ്യവോട്ടുകൾക്കായി നിബന്ധനകളില്ലാത്ത ഹ്രസ്വകാല സഹായം അനുവദിക്കുക",
                "गठबंधन मतों के लिए बिना शर्त अल्पकालिक बेलआउट जारी करें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "GST-313",
            title: (
                "GST Council Weighted Majority Deadlock",
                "ജി.എസ്.ടി കൗൺസിൽ ഭൂരിപക്ഷ വോട്ടിംഗിലെ സ്തംഭനാവസ്ഥ",
                "जीएसटी परिषद भारित बहुमत गतिरोध",
            ),
            briefing: (
                "Industrial and agrarian states clash over rate rationalization on essentials vs. luxury goods.",
                "അവശ്യവസ്തുക്കളുടെയും ആഡംബര വസ്തുക്കളുടെയും നികുതി നിരക്കുകളെച്ചൊല്ലി വ്യവസായ-കാർഷിക സംസ്ഥാനങ്ങൾ തമ്മിൽ തർക്കം.",
                "आवश्यक बनाम विलासिता वस्तुओं की दरों के युक्तिसंगत बनाने पर औद्योगिक और कृषि राज्यों में टकराव है।",
            ),
            lead_persona_id: "arjun_deshmukh",
            affected_state_id: Some("ST-02"),
            civic_concept_slug: "gst-council-cooperative-federalism",
            sreyas: (
                "Broker 3/4 consensus with transitional state compensation",
                "സംസ്ഥാനങ്ങൾക്ക് നഷ്ടപരിഹാര ഉറപ്പോടെ മുക്കാൽ ഭൂരിപക്ഷ സമവായം ഉണ്ടാക്കുക",
                "संक्रमणकालीन राज्य मुआवजे के साथ तीन-चौथाई सर्वसम्मति बनाएँ",
            ),
            preyas: (
                "Push Union-weighted agenda despite coastal dissent",
                "തീരദേശ സംസ്ഥാനങ്ങളുടെ വിയോജിപ്പ് അവഗണിച്ച് കേന്ദ്ര അജണ്ട അടിച്ചേൽപ്പിക്കുക",
                "तटीय राज्यों के विरोध के बावजूद केंद्रीय एजेंडा आगे बढ़ाएँ",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "FIN-314",
            title: (
                "Opaque Corporate Donation vs. Micro-Donor Pledge",
                "രഹസ്യ കോർപ്പറേറ്റ് സംഭാവനയും ചെറുകിട ദാതാക്കളുടെ പ്രതിജ്ഞയും",
                "अपारदर्शी कॉर्पोरेट चंदा बनाम सूक्ष्म-दाता संकल्प",
            ),
            briefing: (
                "A conglomerate under SIB audit offers a massive anonymous election-fund contribution.",
                "എസ്.ഐ.ബി ഓഡിറ്റിന് വിധേയമായ ഒരു വൻകിട കമ്പനി ഭീമമായ രഹസ്യ തിരഞ്ഞെടുപ്പ് ഫണ്ട് വാഗ്ദാനം ചെയ്യുന്നു.",
                "एसआईबी ऑडिट के दायरे में एक बड़े समूह ने भारी गुमनाम चुनावी चंदे की पेशकश की है।",
            ),
            lead_persona_id: "justice_subramanian",
            affected_state_id: None,
            civic_concept_slug: "electoral-finance-disclosure-article-19",
            sreyas: (
                "Reject opaque funds & publish real-time UPI micro-donor ledger",
                "രഹസ്യ ഫണ്ട് നിരസിച്ച് തത്സമയ യു.പി.ഐ ചെറുകിട സംഭാവന ലെഡ്ജർ പ്രസിദ്ധീകരിക്കുക",
                "गुमनाम चंदा ठुकराएँ और रियल-टाइम यूपीआई सूक्ष्म-दाता बही प्रकाशित करें",
            ),
            preyas: (
                "Accept opaque bond mechanism to outspend rivals",
                "എതിരാളികളെക്കാൾ പണം ചെലവഴിക്കാൻ രഹസ്യ ബോണ്ട് സംവിധാനം സ്വീകരിക്കുക",
                "प्रतिद्वंद्वियों से अधिक खर्च करने हेतु अपारदर्शी बॉन्ड चंदा स्वीकार करें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "JUD-315",
            title: (
                "Apex Constitutional Court Review on Federal Rights",
                "ഫെഡറൽ അവകാശങ്ങളിൽ സുപ്രീം ഭരണഘടനാ കോടതിയുടെ പുനഃപരിശോധന",
                "संघीय अधिकारों पर सर्वोच्च संवैधानिक न्यायालय की समीक्षा",
            ),
            briefing: (
                "Multiple states challenge Union cess expansion and Money Bill certifications.",
                "കേന്ദ്ര സെസ് വർദ്ധനവിനും ധനബിൽ സാക്ഷ്യപ്പെടുത്തലുകൾക്കുമെതിരെ നിരവധി സംസ്ഥാനങ്ങൾ കോടതിയെ സമീപിച്ചു.",
                "कई राज्यों ने संघीय उपकर विस्तार और धन विधेयक प्रमाणीकरण को न्यायालय में चुनौती दी है।",
            ),
            lead_persona_id: "kabir_kulkarni",
            affected_state_id: None,
            civic_concept_slug: "cag-audit-vs-judicial-verdict",
            sreyas: (
                "Accept court guidelines & codify transparent fiscal rules",
                "കോടതി മാർഗ്ഗനിർദ്ദേശങ്ങൾ അംഗീകരിച്ച് സുതാര്യമായ ധനകാര്യ ചട്ടങ്ങൾ നിയമമാക്കുക",
                "न्यायालय के दिशा-निर्देश स्वीकार कर पारदर्शी वित्तीय नियम संहिताबद्ध करें",
            ),
            preyas: (
                "Launch media campaign questioning judicial scrutiny",
                "ജുഡീഷ്യൽ പരിശോധനയെ ചോദ്യം ചെയ്ത് മാധ്യമ പ്രചാരണം നടത്തുക",
                "न्यायिक समीक्षा पर सवाल उठाते हुए मीडिया अभियान चलाएँ",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "ECO-316",
            title: (
                "Himachalya Cloudburst & Ecological Devolution",
                "ഹിമാചല്യയിലെ മേഘവിസ്ഫോടനവും പാരിസ്ഥിതിക ധനവിഹിതവും",
                "हिमाचल्य बादल फटना एवं पारिस्थितिक हस्तांतरण",
            ),
            briefing: (
                "Fragile mountain highways collapse during extreme rainfall; forest weight is contested.",
                "അതിതീവ്ര മഴയിൽ മലയോര ഹൈവേകൾ തകർന്നു; വനസംരക്ഷണ വിഹിതം വർദ്ധിപ്പിക്കണമെന്ന ആവശ്യം ശക്തമായി.",
                "अत्यधिक वर्षा से संवेदनशील पर्वतीय राजमार्ग ढह गए हैं; वन-पारिस्थितिकी भार पर बहस तेज है।",
            ),
            lead_persona_id: "nikhil_mathew",
            affected_state_id: Some("ST-08"),
            civic_concept_slug: "finance-commission-horizontal-devolution",
            sreyas: (
                "Raise ecological weight & fund resilient decentralized infra",
                "പാരിസ്ഥിതിക വിഹിതം ഉയർത്തി സുസ്ഥിര പ്രാദേശിക അടിസ്ഥാന സൗകര്യങ്ങൾക്ക് ഫണ്ട് നൽകുക",
                "पारिस्थितिक भार बढ़ाएँ और सुरक्षित विकेंद्रित अवसंरचना को निधि दें",
            ),
            preyas: (
                "Prioritize mega-corridors over ecological audits",
                "പാരിസ്ഥിതിക ഓഡിറ്റുകൾ അവഗണിച്ച് വൻകിട ഇടനാഴികൾക്ക് മുൻഗണന നൽകുക",
                "पारिस्थितिक ऑडिट को अनदेखा कर मेगा-कॉरिडोर को प्राथमिकता दें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "MED-317",
            title: (
                "National Media Polarization & Grassroots Yatra",
                "ദേശീയ മാധ്യമ ധ്രുവീകരണവും ജനസമ്പർക്ക യാത്രയും",
                "राष्ट्रीय मीडिया ध्रुवीकरण एवं जन-संवाद यात्रा",
            ),
            briefing: (
                "Concentrated television networks amplify partisan narratives diverging from ground wages.",
                "യാഥാർത്ഥ്യമായ വേതന കണക്കുകളിൽ നിന്ന് മാറി പക്ഷപാതപരമായ വാർത്തകൾ വൻകിട ചാനലുകൾ പ്രചരിപ്പിക്കുന്നു.",
                "केंद्रित टेलीविजन नेटवर्क जमीनी मजदूरी के आंकड़ों से भिन्न पक्षपातपूर्ण विमर्श फैला रहे हैं।",
            ),
            lead_persona_id: "zoya_siddiqui",
            affected_state_id: Some("ST-05"),
            civic_concept_slug: "parliamentary-question-hour-accountability",
            sreyas: (
                "Launch cross-state listening Yatra & Polis townhalls",
                "സംസ്ഥാനങ്ങൾ തോറും ശ്രവണയാത്രയും പോളിസ് ജനസഭകളും സംഘടിപ്പിക്കുക",
                "अंतर-राज्यीय जन-संवाद यात्रा और पॉलिस टाउनहॉल प्रारंभ करें",
            ),
            preyas: (
                "Deploy state ad-spend leverage to coerce friendly coverage",
                "അനുകൂല വാർത്തകൾക്കായി സർക്കാർ പരസ്യച്ചെലവ് സമ്മർദ്ദായുധമാക്കുക",
                "अनुकूल कवरेज हेतु सरकारी विज्ञापन व्यय का दबाव इस्तेमाल करें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "WHP-318",
            title: (
                "Coalition Floor Test & 10th Schedule Crisis",
                "സഖ്യകക്ഷി വിശ്വാസവോട്ടും പത്താം ഷെഡ്യൂൾ പ്രതിസന്ധിയും",
                "गठबंधन शक्ति परीक्षण एवं 10वीं अनुसूची संकट",
            ),
            briefing: (
                "38 regional MPs threaten abstention unless the 16th FC award restores horizontal equity.",
                "16-ാം ധനകാര്യ കമ്മീഷൻ വിഹിതനീതി പുനഃസ്ഥാപിച്ചില്ലെങ്കിൽ വോട്ടെടുപ്പിൽ നിന്ന് വിട്ടുനിൽക്കുമെന്ന് 38 പ്രാദേശിക എം.പിമാർ മുന്നറിയിപ്പ് നൽകി.",
                "16वें वित्त आयोग में क्षैतिज न्याय बहाल न होने पर 38 क्षेत्रीय सांसदों ने मतदान से अनुपस्थित रहने की चेतावनी दी है।",
            ),
            lead_persona_id: "vikramaditya_rao",
            affected_state_id: Some("ST-04"),
            civic_concept_slug: "anti-defection-tenth-schedule",
            sreyas: (
                "Negotiate open constitutional compact & face clean Floor Test",
                "തുറന്ന ഭരണഘടനാ കരാർ ഉണ്ടാക്കി സുതാര്യമായ വിശ്വാസവോട്ടിനെ നേരിടുക",
                "खुला संवैधानिक समझौता करें और निष्पक्ष शक्ति परीक्षण का सामना करें",
            ),
            preyas: (
                "Induce backroom defections below 2/3 threshold",
                "മൂന്നിൽ രണ്ട് പരിധിക്ക് താഴെ രഹസ്യ കൂറുമാറ്റങ്ങൾക്ക് പ്രേരിപ്പിക്കുക",
                "दो-तिहाई सीमा के नीचे पर्दे के पीछे दल-बदल को बढ़ावा दें",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "BUD-319",
            title: (
                "Pre-Election Vote-on-Account & Institutional Legacy",
                "തിരഞ്ഞെടുപ്പിന് മുമ്പുള്ള വോട്ട്-ഓൺ-അക്കൗണ്ടും സ്ഥാപനപരമായ പാരമ്പര്യവും",
                "चुनाव-पूर्व लेखानुदान एवं संस्थागत विरासत",
            ),
            briefing: (
                "Final fiscal statement before the Republic enters General Elections.",
                "റിപ്പബ്ലിക് പൊതുതിരഞ്ഞെടുപ്പിലേക്ക് കടക്കുന്നതിന് മുമ്പുള്ള അന്തിമ ധനകാര്യ പ്രസ്താവന.",
                "गणराज्य के आम चुनावों में प्रवेश करने से पहले अंतिम राजकोषीय वक्तव्य।",
            ),
            lead_persona_id: "devika_menon",
            affected_state_id: None,
            civic_concept_slug: "no-confidence-motion-floor-test",
            sreyas: (
                "Present honest fiscal whitepaper & protect FRBM glidepath",
                "സത്യസന്ധമായ ധനകാര്യ ധവളപത്രം അവതരിപ്പിച്ച് എഫ്.ആർ.ബി.എം ലക്ഷ്യം സംരക്ഷിക്കുക",
                "ईमानदार राजकोषीय श्वेतपत्र प्रस्तुत कर एफआरबीएम पथ की रक्षा करें",
            ),
            preyas: (
                "Announce unfunded populist giveaways & hide off-budget debt",
                "ഫണ്ടില്ലാത്ത ജനപ്രിയ പ്രഖ്യാപനങ്ങൾ നടത്തി ബജറ്റിന് പുറത്തുള്ള കടം മറച്ചുവെക്കുക",
                "बिना वित्तीय प्रावधान लोकलुभावन घोषणाएँ करें और ऑफ-बजट ऋण छिपाएँ",
            ),
            requires_dual_key: false,
        },
        TrilingualDossierSeed {
            code: "ELC-320",
            title: (
                "General Election Mandate & Historical Reckoning",
                "പൊതുതിരഞ്ഞെടുപ്പ് ജനവിധിയും ചരിത്രപരമായ വിലയിരുത്തലും",
                "आम चुनाव जनादेश एवं ऐतिहासिक मूल्यांकन",
            ),
            briefing: (
                "540 constituencies vote across 8 States and Indraprastha NCT — citizens judge your 5-year record.",
                "8 സംസ്ഥാനങ്ങളിലെയും ഇന്ദ്രപ്രസ്ഥ എൻ.സി.ടിയിലെയും 540 മണ്ഡലങ്ങളിൽ വോട്ടെടുപ്പ് — പൗരന്മാർ നിങ്ങളുടെ അഞ്ചുവർഷത്തെ ഭരണം വിലയിരുത്തുന്നു.",
                "8 राज्यों और इंद्रप्रस्थ एनसीटी के 540 निर्वाचन क्षेत्रों में मतदान — नागरिक आपके 5-वर्षीय कार्यकाल का निर्णय कर रहे हैं।",
            ),
            lead_persona_id: "priya_krishnan",
            affected_state_id: None,
            civic_concept_slug: "no-confidence-motion-floor-test",
            sreyas: (
                "Stand on verified [T] development, HDI & institutional record",
                "സ്ഥിരീകരിച്ച [T] വികസന, എച്ച്.ഡി.ഐ, സ്ഥാപന നേട്ടങ്ങളുടെ പേരിൽ ജനവിധി തേടുക",
                "सत्यापित [T] विकास, मानव विकास सूचकांक और संस्थागत रिकॉर्ड पर जनादेश मांगें",
            ),
            preyas: (
                "Run polarization & media-dominance blitz",
                "ധ്രുവീകരണവും മാധ്യമ ആധിപത്യവും ഉപയോഗിച്ച് പ്രചാരണം നടത്തുക",
                "ध्रुवीकरण और मीडिया प्रभुत्व का आक्रामक अभियान चलाएँ",
            ),
            requires_dual_key: false,
        },
    ];

    entries
        .iter()
        .enumerate()
        .map(|(i, e)| QuarterDossier {
            quarter: (i + 1) as u8,
            code: e.code.into(),
            title: LocalizedText::new(e.title.0, e.title.1, e.title.2),
            briefing: LocalizedText::new(e.briefing.0, e.briefing.1, e.briefing.2),
            lead_persona_id: e.lead_persona_id.into(),
            affected_state_id: e.affected_state_id.map(String::from),
            civic_concept_slug: e.civic_concept_slug.into(),
            sreyas_label: LocalizedText::new(e.sreyas.0, e.sreyas.1, e.sreyas.2),
            preyas_label: LocalizedText::new(e.preyas.0, e.preyas.1, e.preyas.2),
            requires_dual_key: e.requires_dual_key,
        })
        .collect()
}
