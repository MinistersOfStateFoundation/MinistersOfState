#![forbid(unsafe_code)]

use mos_core::{CivicConceptEntry, LocalizedText};

/// Returns all 16 canonical `Innvt.CivicConcepts.v1` entries bridging fictional game mechanics
/// strictly ONE-WAY to Rashtreeya's real-world non-partisan constitutional references.
pub fn civic_concepts_v1() -> Vec<CivicConceptEntry> {
    vec![
        CivicConceptEntry {
            slug: "minister-of-state-independent-vs-attached".into(),
            game_system: "mos_sim::parliament::dual_key_mos".into(),
            constitutional_anchor: "Constitution of India, Articles 74–75 & Transaction of Business Rules".into(),
            titles: LocalizedText::new(
                "Minister of State: Attached vs. Independent Charge",
                "സഹമന്ത്രി: അറ്റാച്ച്ഡ് vs സ്വതന്ത്ര ചുമതല",
                "राज्य मंत्री: संबद्ध बनाम स्वतंत्र प्रभार",
            ),
            plain_summary: LocalizedText::new(
                "A Minister of State (Independent Charge) heads a ministry directly without reporting to a Cabinet Minister, whereas an attached MoS assists a Cabinet Minister with delegated portfolios.",
                "സ്വതന്ത്ര ചുമതലയുള്ള സഹമന്ത്രി കാബിനറ്റ് മന്ത്രിക്ക് കീഴിലല്ലാതെ മന്ത്രാലയം നയിക്കുന്നു; അറ്റാച്ച്ഡ് സഹമന്ത്രി കാബിനറ്റ് മന്ത്രിയെ സഹായിക്കുന്നു.",
                "स्वतंत्र प्रभार वाले राज्य मंत्री सीधे मंत्रालय का नेतृत्व करते हैं, जबकि संबद्ध राज्य मंत्री कैबिनेट मंत्री के साथ दायित्व निभाते हैं।",
            ),
            primary_source_urls: vec!["https://indiacode.nic.in/".into(), "https://cabsec.gov.in/".into()],
        },
        CivicConceptEntry {
            slug: "finance-commission-horizontal-devolution".into(),
            game_system: "mos_sim::fiscal::horizontal_devolution".into(),
            constitutional_anchor: "Constitution of India, Articles 270 & 280".into(),
            titles: LocalizedText::new(
                "Finance Commission & Horizontal Tax Devolution",
                "ധനകാര്യ കമ്മീഷനും നികുതി വിഭജനവും",
                "वित्त आयोग और क्षैतिज कर हस्तांतरण",
            ),
            plain_summary: LocalizedText::new(
                "Constituted every five years under Article 280 to recommend how net Union tax proceeds are shared vertically between Union and States and horizontally among States.",
                "കേന്ദ്ര നികുതി വരുമാനം കേന്ദ്രവും സംസ്ഥാനങ്ങളും തമ്മിലും സംസ്ഥാനങ്ങൾക്കിടയിലും പങ്കിടാൻ ഓരോ 5 വർഷത്തിലും ആർട്ടിക്കിൾ 280 പ്രകാരം രൂപീകരിക്കുന്ന ഭരണഘടനാ സമിതി.",
                "अनुच्छेद 280 के तहत प्रत्येक 5 वर्ष में गठित संवैधानिक वित्त आयोग संघ और राज्यों के बीच शुद्ध कर राजस्व के बंटवारे की सिफारिश करता है।",
            ),
            primary_source_urls: vec!["https://fincomindia.nic.in/".into(), "https://indiacode.nic.in/".into()],
        },
        CivicConceptEntry {
            slug: "cesses-surcharges-vs-divisible-pool".into(),
            game_system: "mos_sim::fiscal::divisible_pool".into(),
            constitutional_anchor: "Constitution of India, Article 271".into(),
            titles: LocalizedText::new(
                "Cesses & Surcharges vs. Divisible Tax Pool",
                "സെസ്സുകളും സർചാർജുകളും vs വിഭജന നികുതി ശേഖരം",
                "उपकर और अधिभार बनाम विभाज्य कर पूल",
            ),
            plain_summary: LocalizedText::new(
                "Under Article 271, Parliament may levy cesses and surcharges for specific Union purposes; unlike regular Union taxes, these proceeds are excluded from the divisible pool shared with States.",
                "ആർട്ടിക്കിൾ 271 പ്രകാരം പാർലമെന്റിന് ചുമത്തുന്ന സെസ്സുകളും സർചാർജുകളും സംസ്ഥാനങ്ങളുമായി പങ്കിടുന്ന വിഭജന നികുതി ശേഖരത്തിൽ ഉൾപ്പെടുന്നില്ല.",
                "अनुच्छेद 271 के अंतर्गत संसद द्वारा लगाए गए उपकर और अधिभार राज्यों के साथ साझा किए जाने वाले विभाज्य कर पूल से बाहर रहते हैं।",
            ),
            primary_source_urls: vec!["https://indiacode.nic.in/".into(), "https://cag.gov.in/".into()],
        },
        CivicConceptEntry {
            slug: "seventh-schedule-union-state-concurrent-lists".into(),
            game_system: "mos_sim::parliament::jurisdiction".into(),
            constitutional_anchor: "Constitution of India, Article 246 & Seventh Schedule".into(),
            titles: LocalizedText::new(
                "Seventh Schedule: Union, State & Concurrent Lists",
                "ഏഴാം പട്ടിക: യൂണിയൻ, സംസ്ഥാന, കൺകറന്റ് ലിസ്റ്റുകൾ",
                "सातवीं अनुसूची: संघ, राज्य और समवर्ती सूचियाँ",
            ),
            plain_summary: LocalizedText::new(
                "Divides legislative jurisdiction between Parliament (Union List), State Legislatures (State List), and shared domains (Concurrent List where Union law prevails on conflict).",
                "പാർലമെന്റിനും സംസ്ഥാന നിയമസഭകൾക്കും ഇടയിലുള്ള നിയമനിർമ്മാണ അധികാരങ്ങൾ യൂണിയൻ, സംസ്ഥാന, കൺകറന്റ് ലിസ്റ്റുകളായി വിഭജിക്കുന്നു.",
                "संसद (संघ सूची), राज्य विधानमंडलों (राज्य सूची) और साझा विषयों (समवर्ती सूची) के बीच विधायी अधिकारों का विभाजन करती है।",
            ),
            primary_source_urls: vec!["https://indiacode.nic.in/".into(), "https://prsindia.org/".into()],
        },
        CivicConceptEntry {
            slug: "money-bill-vs-ordinary-bill".into(),
            game_system: "mos_sim::parliament::bill_route".into(),
            constitutional_anchor: "Constitution of India, Articles 109 & 110".into(),
            titles: LocalizedText::new(
                "Money Bill vs. Ordinary Bill",
                "മണി ബിൽ vs സാധാരണ ബിൽ",
                "धन विधेयक बनाम साधारण विधेयक",
            ),
            plain_summary: LocalizedText::new(
                "An Ordinary Bill requires passage in both Houses; a Money Bill certified under Article 110 can only originate in the Lower House and the Upper House cannot reject or amend it beyond 14 days.",
                "സാധാരണ ബിൽ ഇരുസഭകളും പാസാക്കണം; ആർട്ടിക്കിൾ 110 പ്രകാരമുള്ള മണി ബിൽ ലോക്‌സഭയിൽ മാത്രം അവതരിപ്പിക്കുകയും രാജ്യസഭയ്ക്ക് 14 ദിവസത്തിനപ്പുറം തടയാനാകാതെ വരികയും ചെയ്യുന്നു.",
                "साधारण विधेयक दोनों सदनों से पारित होना आवश्यक है; अनुच्छेद 110 के तहत प्रमाणित धन विधेयक पर राज्य सभा केवल 14 दिन तक सिफारिश कर सकती है।",
            ),
            primary_source_urls: vec!["https://sansad.in/".into(), "https://prsindia.org/".into()],
        },
        CivicConceptEntry {
            slug: "anti-defection-tenth-schedule".into(),
            game_system: "mos_sim::parliament::whip_and_defection".into(),
            constitutional_anchor: "Constitution of India, Tenth Schedule (52nd & 91st Amendments)".into(),
            titles: LocalizedText::new(
                "Anti-Defection Law (Tenth Schedule)",
                "കൂറുമാറ്റ നിരോധന നിയമം (പത്താം പട്ടിക)",
                "दल-बदल विरोधी कानून (दसवीं अनुसूची)",
            ),
            plain_summary: LocalizedText::new(
                "Disqualifies legislators who voluntarily give up party membership or vote contrary to the party whip, with merger exceptions requiring at least two-thirds of legislative party members.",
                "പാർട്ടി വിപ്പ് ലംഘിച്ച് വോട്ട് ചെയ്യുന്നതോ അംഗത്വം ഉപേക്ഷിക്കുന്നതോ ആയ അംഗങ്ങളെ അയോഗ്യരാക്കുന്നു; മൂന്നിൽ രണ്ട് അംഗങ്ങളുടെ ലയനത്തിന് മാത്രം ഇളവുണ്ട്.",
                "पार्टी व्हिप के विरुद्ध मतदान करने या सदस्यता छोड़ने पर अयोग्यता का प्रावधान है; विलय के लिए कम से कम दो-तिहाई सदस्यों की सहमति आवश्यक है।",
            ),
            primary_source_urls: vec!["https://indiacode.nic.in/".into(), "https://prsindia.org/".into()],
        },
        CivicConceptEntry {
            slug: "no-confidence-motion-floor-test".into(),
            game_system: "mos_sim::parliament::floor_test".into(),
            constitutional_anchor: "Constitution of India, Article 75(3)".into(),
            titles: LocalizedText::new(
                "No-Confidence Motion & Parliamentary Floor Test",
                "അവിശ്വാസ പ്രമേയവും സഭാ ഭൂരിപക്ഷ പരിശോധനയും",
                "अविश्वास प्रस्ताव और सदन शक्ति परीक्षण",
            ),
            plain_summary: LocalizedText::new(
                "The Council of Ministers is collectively responsible to the directly elected Lower House; losing a floor vote obligates the government to resign.",
                "മന്ത്രിസഭ തിരഞ്ഞെടുക്കപ്പെട്ട ലോക്‌സഭയോട് കൂട്ടായി ഉത്തരവാദിയാണ്; സഭയിൽ ഭൂരിപക്ഷം നഷ്ടപ്പെട്ടാൽ സർക്കാർ രാജിവെക്കേണ്ടതുണ്ട്.",
                "मंत्रिपरिषद सामूहिक रूप से लोक सभा के प्रति उत्तरदायी है; सदन में बहुमत खोने पर सरकार को त्यागपत्र देना पड़ता है।",
            ),
            primary_source_urls: vec!["https://sansad.in/".into(), "https://indiacode.nic.in/".into()],
        },
        CivicConceptEntry {
            slug: "parliamentary-question-hour-accountability".into(),
            game_system: "mos_sim::parliament::question_hour".into(),
            constitutional_anchor: "Lok Sabha Rules of Procedure (Rules 32–54)".into(),
            titles: LocalizedText::new(
                "Parliamentary Question Hour & Ministerial Accountability",
                "പാർലമെന്റ് ചോദ്യോത്തര വേളയും മന്ത്രിമാരുടെ ഉത്തരവാദിത്തവും",
                "संसदीय प्रश्नकाल और मंत्रिस्तरीय जवाबदेही",
            ),
            plain_summary: LocalizedText::new(
                "The opening hour of parliamentary sittings where MPs put Starred (oral) and Unstarred (written) questions directly to Ministers on public administration and policy outcomes.",
                "ഭരണനടപടികളെയും നയഫലങ്ങളെയും കുറിച്ച് എംപിമാർ മന്ത്രിമാരോട് നേരിട്ട് വാക്കാലുള്ളതും എഴുതിയതുമായ ചോദ്യങ്ങൾ ചോദിക്കുന്ന സഭയുടെ ആദ്യ മണിക്കൂർ.",
                "संसद की बैठक का पहला घंटा जिसमें सांसद मंत्रियों से प्रशासन और नीति परिणामों पर तारांकित और अतारांकित प्रश्न पूछते हैं।",
            ),
            primary_source_urls: vec!["https://sansad.in/".into(), "https://prsindia.org/".into()],
        },
        CivicConceptEntry {
            slug: "cag-audit-vs-judicial-verdict".into(),
            game_system: "mos_sim::institutions::audit_and_courts".into(),
            constitutional_anchor: "Constitution of India, Articles 148–151".into(),
            titles: LocalizedText::new(
                "CAG Audit Estimates vs. Judicial Verdicts",
                "സി.എ.ജി ഓഡിറ്റ് റിപ്പോർട്ടുകൾ vs കോടതി വിധികൾ",
                "सीएजी ऑडिट रिपोर्ट बनाम न्यायिक निर्णय",
            ),
            plain_summary: LocalizedText::new(
                "The Comptroller and Auditor General audits public expenditure and procedural compliance for Parliament; criminal culpability is adjudicated separately by independent courts.",
                "പൊതുചെലവുകളും നടപടിക്രമങ്ങളും പാർലമെന്റിനായി സി.എ.ജി ഓഡിറ്റ് ചെയ്യുന്നു; കുറ്റകൃത്യ ഉത്തരവാദിത്തം സ്വതന്ത്ര കോടതികളാണ് വിധിക്കുന്നത്.",
                "नियंत्रक एवं महालेखा परीक्षक संसद के लिए सार्वजनिक व्यय का ऑडिट करते हैं, जबकि आपराधिक दोषसिद्धि का निर्णय स्वतंत्र न्यायालय करते हैं।",
            ),
            primary_source_urls: vec!["https://cag.gov.in/".into(), "https://sci.gov.in/".into()],
        },
        CivicConceptEntry {
            slug: "frbm-fiscal-deficit-and-debt-to-gsdp".into(),
            game_system: "mos_sim::fiscal::debt_and_frbm".into(),
            constitutional_anchor: "FRBM Act 2003 & Constitution Article 293".into(),
            titles: LocalizedText::new(
                "FRBM Fiscal Deficit Targets & State Borrowing (Art. 293)",
                "എഫ്.ആർ.ബി.എം ധനക്കമ്മി ലക്ഷ്യങ്ങളും സംസ്ഥാന കടമെടുപ്പും",
                "एफआरबीएम राजकोषीय घाटा और राज्य उधारी (अनुच्छेद 293)",
            ),
            plain_summary: LocalizedText::new(
                "Establishes fiscal discipline targets for deficits and debt-to-GDP while Article 293 requires Union consent for State borrowing when a State owes debt to the Union.",
                "ധനക്കമ്മി, പൊതുകടം എന്നിവയ്ക്ക് പരിധി നിശ്ചയിക്കുന്നു; കേന്ദ്രത്തോട് കടബാധ്യതയുള്ള സംസ്ഥാനങ്ങൾക്ക് കടമെടുക്കാൻ ആർട്ടിക്കിൾ 293 പ്രകാരം കേന്ദ്രാനുമതി ആവശ്യമാണ്.",
                "राजकोषीय घाटे और ऋण-जीडीपी अनुपात के लक्ष्य तय करता है; अनुच्छेद 293 के तहत केंद्र से ऋण होने पर राज्यों को उधारी हेतु सहमति लेनी होती है।",
            ),
            primary_source_urls: vec!["https://indiabudget.gov.in/".into(), "https://rbi.org.in/".into()],
        },
        CivicConceptEntry {
            slug: "gst-council-cooperative-federalism".into(),
            game_system: "mos_sim::fiscal::gst_council".into(),
            constitutional_anchor: "Constitution of India, Article 279A".into(),
            titles: LocalizedText::new(
                "GST Council & Cooperative Federalism",
                "ജി.എസ്.ടി കൗൺസിലും സഹകരണ ഫെഡറലിസവും",
                "जीएसटी परिषद और सहकारी संघवाद",
            ),
            plain_summary: LocalizedText::new(
                "Joint Union-State constitutional forum deciding GST rates and exemptions by a 3/4 weighted majority (Union holds 1/3 weight; all States collectively hold 2/3 weight).",
                "ജി.എസ്.ടി നിരക്കുകളും ഇളവുകളും തീരുമാനിക്കുന്ന കേന്ദ്ര-സംസ്ഥാന സംയുക്ത സമിതി; കേന്ദ്രത്തിന് 1/3 വോട്ടും സംസ്ഥാനങ്ങൾക്ക് 2/3 വോട്ടും ഭാരമുണ്ട്.",
                "जीएसटी दरें और छूट तय करने वाला संघ-राज्य मंच जहाँ तीन-चौथाई भारित बहुमत (केंद्र 1/3, राज्य 2/3) से निर्णय होता है।",
            ),
            primary_source_urls: vec!["https://gstcouncil.gov.in/".into(), "https://indiacode.nic.in/".into()],
        },
        CivicConceptEntry {
            slug: "central-bank-autonomy-monetary-policy".into(),
            game_system: "mos_sim::institutions::central_bank".into(),
            constitutional_anchor: "Reserve Bank of India Act 1934 (Section 7 & MPC)".into(),
            titles: LocalizedText::new(
                "Central Bank Autonomy & Monetary Stability",
                "കേന്ദ്ര ബാങ്ക് സ്വയംഭരണവും പണനയ സ്ഥിരതയും",
                "केंद्रीय बैंक स्वायत्तता और मौद्रिक स्थिरता",
            ),
            plain_summary: LocalizedText::new(
                "Balances independent inflation targeting and financial regulation by the central bank against statutory government consultation powers in exceptional public interest.",
                "പണപ്പെരുപ്പ നിയന്ത്രണത്തിനുള്ള കേന്ദ്ര ബാങ്കിന്റെ സ്വയംഭരണവും അസാധാരണ സാഹചര്യങ്ങളിലെ സർക്കാർ കൂടിയാലോചന അധികാരവും തമ്മിലുള്ള സന്തുലിതാവസ്ഥ.",
                "मुद्रास्फीति नियंत्रण के लिए केंद्रीय बैंक की स्वायत्तता और विशेष जनहित में सरकार के परामर्श अधिकार के बीच संतुलन।",
            ),
            primary_source_urls: vec!["https://rbi.org.in/".into(), "https://indiacode.nic.in/".into()],
        },
        CivicConceptEntry {
            slug: "right-to-information-transparency".into(),
            game_system: "mos_sim::institutions::rti_sunlight".into(),
            constitutional_anchor: "Right to Information Act 2005 & Article 19(1)(a)".into(),
            titles: LocalizedText::new(
                "Right to Information (RTI) & Public Accountability",
                "വിവരാവകാശ നിയമവും (RTI) പൊതു ഉത്തരവാദിത്തവും",
                "सूचना का अधिकार (RTI) और सार्वजनिक जवाबदेही",
            ),
            plain_summary: LocalizedText::new(
                "Empowers citizens to request official government records, contract audits, and decision files within statutory timelines to deter administrative opacity.",
                "സർക്കാർ രേഖകളും കരാർ വിവരങ്ങളും നിശ്ചിത സമയത്തിനുള്ളിൽ ആവശ്യപ്പെടാൻ പൗരന്മാർക്ക് അധികാരം നൽകുന്ന സുതാര്യതാ നിയമം.",
                "नागरिकों को निर्धारित समय-सीमा में सरकारी अभिलेख, अनुबंध और निर्णय फाइलें प्राप्त करने का अधिकार देता है।",
            ),
            primary_source_urls: vec!["https://indiacode.nic.in/".into(), "https://cic.gov.in/".into()],
        },
        CivicConceptEntry {
            slug: "grama-sabha-local-self-governance".into(),
            game_system: "mos_sim::party::grassroots_sabha".into(),
            constitutional_anchor: "73rd & 74th Constitutional Amendments (Articles 243A–243ZG)".into(),
            titles: LocalizedText::new(
                "Grama Sabha & Local Self-Governance",
                "ഗ്രാമസഭയും തദ്ദേശ സ്വയംഭരണവും",
                "ग्राम सभा और स्थानीय स्वशासन",
            ),
            plain_summary: LocalizedText::new(
                "Constitutional third tier of democracy enabling every registered voter in a village or ward to deliberate directly on local budgets, beneficiary lists, and public works.",
                "ഗ്രാമത്തിലെയോ വാർഡിലെയോ എല്ലാ വോട്ടർമാർക്കും പ്രാദേശിക ബജറ്റുകളിലും വികസന പദ്ധതികളിലും നേരിട്ട് പങ്കെടുക്കാനുള്ള ഭരണഘടനാ വേദി.",
                "लोकतंत्र का तीसरा संवैधानिक स्तर जहाँ प्रत्येक पंजीकृत मतदाता स्थानीय बजट और जनकार्यों पर प्रत्यक्ष विचार-विमर्श कर सकता है।",
            ),
            primary_source_urls: vec!["https://indiacode.nic.in/".into(), "https://panchayat.gov.in/".into()],
        },
        CivicConceptEntry {
            slug: "internal-party-democracy-omov-recall".into(),
            game_system: "mos_sim::party::ddf_six_pillars".into(),
            constitutional_anchor: "Representation of the People Act 1951 (Section 29A) & Comparative Party Law".into(),
            titles: LocalizedText::new(
                "Internal Party Democracy, OMOV & Recall Safeguards",
                "ആഭ്യന്തര പാർട്ടി ജനാധിപത്യം, OMOV, റീകോൾ സംവിധാനങ്ങൾ",
                "आंतरिक दल लोकतंत्र, OMOV और वापसी सुरक्षा उपाय",
            ),
            plain_summary: LocalizedText::new(
                "Examines how political parties strengthen internal legitimacy via verified One-Member-One-Vote elections, merit filters, independent election authorities, and recall rules.",
                "പരിശോധിച്ച അംഗങ്ങളുടെ നേരിട്ടുള്ള വോട്ടിംഗ് (OMOV), മെറിറ്റ് മാനദണ്ഡങ്ങൾ, സ്വതന്ത്ര തിരഞ്ഞെടുപ്പ് സമിതി എന്നിവയിലൂടെ പാർട്ടി ജനാധിപത്യം ശക്തിപ്പെടുത്തൽ.",
                "सत्यापित एक-सदस्य-एक-मत चुनाव, योग्यता मानदंड, स्वतंत्र चुनाव प्राधिकरण और रीकॉल नियमों से दल के भीतर लोकतंत्र मजबूत करने की प्रणाली।",
            ),
            primary_source_urls: vec!["https://eci.gov.in/".into(), "https://lawcommissionofindia.nic.in/".into()],
        },
        CivicConceptEntry {
            slug: "electoral-finance-disclosure-article-19".into(),
            game_system: "mos_sim::party::fiscal_transparency".into(),
            constitutional_anchor: "Constitution Article 19(1)(a) & Supreme Court Electoral Disclosure Doctrine".into(),
            titles: LocalizedText::new(
                "Electoral Finance Transparency & Voter Right to Know",
                "തിരഞ്ഞെടുപ്പ് ഫണ്ട് സുതാര്യതയും വോട്ടറുടെ അറിയാനുള്ള അവകാശവും",
                "चुनावी वित्त पारदर्शिता और मतदाता का जानने का अधिकार",
            ),
            plain_summary: LocalizedText::new(
                "Constitutional jurisprudence affirming that voters have a fundamental right under Article 19(1)(a) to know major political funding sources to guard against quid pro quo capture.",
                "വലിയ രാഷ്ട്രീയ സംഭാവനകളുടെ ഉറവിടം അറിയാനുള്ള വോട്ടർമാരുടെ അവകാശം ആർട്ടിക്കിൾ 19(1)(a) പ്രകാരം മൗലികമാണെന്ന് വ്യക്തമാക്കുന്ന ഭരണഘടനാ തത്വം.",
                "अनुच्छेद 19(1)(a) के तहत मतदाताओं को बड़े राजनीतिक चंदे के स्रोतों की जानकारी पाने का मौलिक अधिकार सुनिश्चित करने वाला संवैधानिक सिद्धांत।",
            ),
            primary_source_urls: vec!["https://sci.gov.in/".into(), "https://eci.gov.in/".into()],
        },
    ]
}
