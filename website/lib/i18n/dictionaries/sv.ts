import type { SiteDictionary } from "@/lib/i18n/types";

export const svDictionary: SiteDictionary = {
  "locale": "sv",
  "siteTagline": "Öppen källkod efterlevnadskontroller för suveräna Bitcoin bakom institutionella murar.",
  "description": "Bitcoin Quay är en öppen källkodsgaffel av Bitcoin Commons BLVM-noden. Det ger branscher med hög efterlevnad – från och med kreditföreningar och CDFI:er – de öppna kontroller som de behöver för att driva Bitcoin suveränt bakom sina egna väggar.",
  "nonCertificationNotice": "Endast kontrolldesign. Bitcoin Quay är under aktiv utveckling, är inte för produktionsmedlems- eller kunddata och är inte en SOC-, PCI-, NACHA-, HIPAA-, FERPA-, FedRAMP- eller CMMC-certifiering.",
  "difficultyLabels": {
    "First": "Först",
    "Moderate": "Måttlig",
    "High": "Hög",
    "Very High": "Mycket hög"
  },
  "shell": {
    "skipLink": "Hoppa till huvudinnehållet",
    "wordmarkBitcoin": "BITCOIN",
    "wordmarkQuay": "KAJ",
    "nav": {
      "home": "Hem",
      "industries": "industrier",
      "project": "Projekt",
      "ecosystem": "Ecosystem",
      "breakdown": "Fördelning",
      "contact": "Kontakta"
    },
    "footBrand": "MIT License. Independent compliance fork of BTCDecoded/blvm. Public on GitHub — contributions welcome.",
    "footNotice": "Endast kontrolldesign. Bitcoin Quay är under aktiv utveckling, är inte för produktionsmedlems- eller kunddata och är inte en SOC-, PCI-, NACHA-, HIPAA-, FERPA-, FedRAMP- eller CMMC-certifiering.",
    "footLinks": {
      "industries": "industrier",
      "project": "Projekt",
      "ecosystem": "Ecosystem",
      "breakdown": "Fördelning",
      "contact": "Kontakta",
      "commons": "Bitcoin Commons",
      "sitemap": "Webbplatskarta",
      "llms": "LLM Sammanfattning"
    }
  },
  "switcher": {
    "heroAriaLabel": "Utgåvor av webbplatsens språk",
    "heroLabel": "13 språk",
    "headerAriaLabel": "Välj språk",
    "headerMenuId": "header-lang-meny",
    "footerAriaLabel": "Språkkatalog"
  },
  "breadcrumbs": {
    "ariaLabel": "Brödsmula",
    "home": "Hem"
  },
  "faqSection": {
    "kicker": "Frågor & svar",
    "defaultHeading": "Vanliga frågor",
    "defaultIntro": "Direkta svar på vanlig engelska, i linje med vår kontrolldesigndokumentation."
  },
  "routes": {
    "home": {
      "key": "home",
      "path": "/",
      "navLabel": "Hem",
      "title": "Bitcoin Quay — Öppna kontroller för suveräna Bitcoin",
      "ogTitle": "Bitcoin bakom institutionella murar — öppna kontroller för suveräna Bitcoin",
      "description": "Bitcoin Quay är en öppen källkodsgaffel av Bitcoin Commons BLVM-noden. Det ger branscher med hög efterlevnad – från och med kreditföreningar och CDFI:er – de öppna kontroller som de behöver för att driva Bitcoin suveränt bakom sina egna väggar.",
      "keywords": [
        "Bitcoin kaj",
        "suverän Bitcoin-efterlevnad",
        "öppen källkod för Bitcoin-styrning",
        "Bitcoin bakom institutionella väggar",
        "BLVM överensstämmelse gaffel",
        "Bitcoin Commons gaffel",
        "kreditunion Bitcoin nod",
        "CDFI Bitcoin-infrastruktur",
        "Dual-control Bitcoin-godkännanden"
      ],
      "sitemapPriority": 1,
      "changeFrequency": "weekly"
    },
    "industries": {
      "key": "industries",
      "path": "/industries",
      "navLabel": "industrier",
      "title": "Branscher & certifieringar",
      "ogTitle": "Nio högkompatibla sektorer på en öppen Bitcoin-kärna",
      "description": "Utforska de nio reglerade sektorerna Bitcoin Quay-målen – från och med kreditföreningar och CDFI:er – plus kontrollövergångar för NCUA, SOC, FERPA, FinCEN, HIPAA, NERC CIP, FedRAMP och CMMC. Endast kontrolldesign.",
      "keywords": [
        "Bitcoin för kreditföreningar",
        "CDFI Bitcoin-infrastruktur",
        "NCUA examensbevis Bitcoin nod",
        "icke-vinstdrivande Bitcoin-styrning",
        "utbildning FERPA Bitcoin gräns",
        "MSB FinCEN Bitcoin-efterlevnadskontroller",
        "bankförsäkring Bitcoin dubbel kontroll",
        "sjukvård HIPAA Bitcoin kontroll övergångsställe",
        "energi NERC CIP Bitcoin styrning",
        "regeringens FedRAMP CMMC Bitcoin kontrollmappning"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "project": {
      "key": "project",
      "path": "/project",
      "navLabel": "Projekt",
      "title": "Projektet",
      "ogTitle": "Varför högkompatibel Bitcoin-programvara hör hemma i det fria",
      "description": "Why regulated Bitcoin controls should be open source, how the Bitcoin Quay repository tracks BTCDecoded/blvm under the MIT license, and how to contribute on GitHub.",
      "keywords": [
        "programvara för öppen källkod",
        "Rust Bitcoin-efterlevnadslåda",
        "Bitcoin Commons BLVM gaffel",
        "loggkod för dubbelkontroll",
        "MIT licensierad Bitcoin-efterlevnad",
        "öppen källkod för finansiella examensbevis",
        "bidra till Bitcoin Quay"
      ],
      "sitemapPriority": 0.85,
      "changeFrequency": "monthly"
    },
    "ecosystem": {
      "key": "ecosystem",
      "path": "/ecosystem",
      "navLabel": "Ecosystem",
      "title": "Ecosystem & core-query partners",
      "ogTitle": "Discovery directory & core-query producers",
      "description": "Curated directory of third-party tools and named core-query totals producers (including Galoy for the information-sharing beachhead). Discovery only — not the TOML integration allowlist or an endorsement.",
      "keywords": [
        "Bitcoin Quay ecosystem",
        "core-query connector",
        "Galoy core-query",
        "credit union Bitcoin sidecars",
        "BLVM compliance integrations",
        "information sharing beachhead"
      ],
      "sitemapPriority": 0.75,
      "changeFrequency": "monthly"
    },
    "breakdown": {
      "key": "breakdown",
      "path": "/breakdown",
      "navLabel": "Fördelning",
      "title": "Fullständig uppdelning",
      "ogTitle": "Nod, profiler och SDK – fullständig teknisk uppdelning av Bitcoin Quay",
      "description": "Fullständig arkitektonisk uppdelning av Bitcoin Quay: Nodkärna kontra TOML industriprofiler kontra SDK-appar, svårighetsrankningar i nio sektorer, ramverksövergångsmatris, delade kontroller, hårda avslag och ordlista.",
      "keywords": [
        "maker checker Bitcoin-styrning",
        "bifoga endast bevislogg",
        "Tillståndslista för Bitcoin-integrering",
        "nodprofiler SDK-arkitektur",
        "Examinator skrivskyddad Bitcoin-export",
        "SOC 1 SOC 2 Bitcoin övergångsställe",
        "icke-frihetsberövande Bitcoin-efterlevnadslager",
        "BLVM separat efterlevnadsprocess"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "contact": {
      "key": "contact",
      "path": "/contact",
      "navLabel": "Kontakta",
      "title": "Kontakta",
      "ogTitle": "Contact Bitcoin Quay — CU/CDFI updates and GitHub contributions",
      "description": "Reach Bitcoin Quay by email for Credit Union and CDFI release updates or institutional briefings. Open-source contributions happen on GitHub. No form storage or member data.",
      "keywords": [
        "Credit Union Bitcoin releaseuppdateringar",
        "CDFI Bitcoin pilotuppdateringar",
        "Bitcoin Quay GitHub contribute",
        "institutionell Bitcoin-briefing",
        "Bitcoin Quay-kontakt"
      ],
      "sitemapPriority": 0.6,
      "changeFrequency": "monthly"
    }
  },
  "constellation": {
    "ariaLabel": "Inrikta dig på sektorer med hög efterlevnad i utrullningsordning, med början i kreditföreningar och CDFI:er",
    "tag": "Utrullningskonstellation",
    "meta": "9 reglerade sektorer · #1 livetestare redo",
    "core": "BLVM + KAJKÄRNA",
    "firstTierLabel": "Första · livetestare"
  },
  "lexicon": {
    "sectionAriaLabel": "Kaj — ordboksinlägg",
    "kicker": "Etymologi och betydelse",
    "headword": "quay",
    "pronunciationCue": "uttalas \"kee\" (rimmar på nyckel)",
    "partOfSpeech": "substantiv · sjöfart",
    "originNote": "Gammal fransk kai · Celtic cai",
    "senseMaritimeTag": "maritima",
    "senseMaritime": "En solid sten- eller betonglandning byggd längs farbart vatten där fartyg förtöjer säkert för att lasta och lossa.",
    "senseInstitutionalTag": "Bitcoin kaj",
    "senseInstitutional": "Den solida efterlevnadslandningen där reglerade institutioner förtöjer till det öppna Bitcoin-nätverket säkert bakom sina egna väggar.",
    "caption": "Öppet vatten stannar uppströms vid The Bitcoin Commons (BTCDecoded/blvm); kajen är den inspekterbara hamnmuren din styrelse och examinatorer kan verifiera.",
    "institutionalDescription": "Den solida efterlevnadslandningen där reglerade institutioner förtöjer till det öppna Bitcoin-nätverket säkert bakom sina egna väggar."
  },
  "home": {
    "hero": {
      "kicker": "Överensstämmelse med öppen källkod för suveräna Bitcoin",
      "title": "Bitcoin bakom institutionella väggar.",
      "subtitle": "Öppna kontroller för världens sektorer som uppfyller de högsta kraven.",
      "catchphrase": "Vi överbryggar Bitcoin till kreditföreningar, sjukhus, allmännyttiga företag och offentliga institutioner genom att ge dem gratis, inspekterbara verktyg för att köra det själva – utan att lämna ut nycklarna eller revisionsspåret till en stängd leverantör.",
      "ctaUsersLabel": "Utforska branscher och certifieringar",
      "ctaContributorsLabel": "Utforska projektet"
    },
    "helloWorld": {
      "kicker": "Hej världen",
      "heading": "Varför ska högkompatibel programvara vara öppen källkod?",
      "paragraphs": [
        "Just nu, om en kreditförening, sjukhus eller stadskontor vill röra Bitcoin, står de inför en ful avvägning. Antingen stannar de vid sidan av, eller så skriver de på ett kontrakt med en leverantör med sluten källkod och säger till sin examinator: \"Lita på oss, leverantören hanterar det.\"",
        "Granskare hatar svarta lådor. När regler är gömda i proprietär programvara kan ingen – inte riskansvarig, inte revisorn och inte allmänheten – verifiera hur godkännanden faktiskt fungerar eller bevisa att en enda person inte kunde kringgå dem.",
        "Bitcoin Quay vänder på den modellen. Varje efterlevnadskontroll – dubbla godkännanden, bilagda bevisloggar och strikta godkännandelistor för anslutningar – lever i vanlig, läsbar öppen källkod. Vi säljer inte ett SaaS-abonnemang; vi bygger en bro för allmänheten så att reglerade institutioner kan köra Bitcoin på sin egen hårdvara och bevisa varje steg i hur de fungerar."
      ],
      "peekAhead": "Nästa upp: den verkliga gruppen vi bevisar detta med först – och varför att börja bakom kreditföreningsmurar låser upp allt som följer."
    },
    "sneakPeek": {
      "kicker": "Smygtitt · Sektor #1",
      "heading": "Börjar med kreditföreningar och CDFI:er.",
      "body": "Kreditföreningar och Community Development Financial Institutions (CDFI) finns för att tjäna riktiga människor – inte Wall Streets aktieägare. De är också bland de mest noggrant granskade institutionerna i Amerika, med medlemmar, volontärstyrelser, federala eller statliga granskare och betalningspartners som alla tittar på varje rörelse. Att ge kreditföreningar och CDFI-kompatibla tillgång till Bitcoin bakom sina egna väggar innebär att deras medlemmar kan delta i ett öppet monetärt nätverk utan att lämna den pålitliga institutionen som betjänar deras grannskap. Eftersom levande kreditföreningstestare är redo att sätta dessa kontroller genom verklig granskning idag, är det här Bitcoin Quay börjar.",
      "ctaLabel": "Kreditförening eller CDFI-chef? E-post för releaseuppdateringar"
    },
    "deeperDive": {
      "kicker": "Den stora bilden",
      "heading": "En delad kärna. Modulära regler för nio reglerade sektorer.",
      "intro": "Efterlevnad ser väldigt annorlunda ut från en lokal kreditförening till ett sjukhus till den amerikanska militären – på ytan. Undertill behöver nästan varje reglerad organisation exakt samma säkerhetsmekanik: två personer på känsliga förändringar, en oredigerbar registrering av vad som hände, en kort godkännandelista över godkända externa anslutningar och en skrivskyddad vy för examinatorer.",
      "orderNote": "Vi kartlägger nio sektorer i ordningsföljd efter regulatoriska och operativa svårigheter – vi håller alltid kreditföreningar och CDFI först eftersom livetestare är redo nu, följt av ideella organisationer, utbildning, betalningar/MSB, bank och försäkring, hälsovård, energi och allmännyttiga företag, civila myndigheter och amerikanska militärer.",
      "layers": [
        {
          "name": "1. Nod (delad kärna)",
          "gloss": "Spårar uppströms Bitcoin Commons BLVM-noden och kopplar ihop den med Quay-kontrollmotorn: dubbel kontroll, endast tilläggsbevis, anslutningsgodkännandelistor och hårda säkerhetsavslagningar."
        },
        {
          "name": "2. Profiler (industripaket)",
          "gloss": "Konfigurationsfiler för ren text som växlar i varje sektors tillåtna kopplingar, datamaskeringsregler och övergångskriterier för auditörer – utan att någonsin splittra kärnmotorn."
        },
        {
          "name": "3. SDK (modulära appar)",
          "gloss": "Separata verktyg byggda ovanpå – som operatörskonsoler, Lightning-leverantörsväljare och examenspaketexportörer – som bara pratar igenom kärnans godkännandelista."
        }
      ],
      "ctaLabel": "Läs hela uppdelningen och diagram"
    },
    "commonsStrip": {
      "kicker": "Upstream Foundation",
      "heading": "Byggd på Bitcoin Decoded & The Bitcoin Commons.",
      "paragraph": "Bitcoin Quay är en oberoende efterlevnadsgaffel för BTCDecoded/blvm full-noden. Bitcoin Commons upprätthåller uppströms Bitcoin-valideringsmotor, nodbinär och releaseverktyg i det fria. Quay håller den konsensus- och nodgrunden orörd och lägger till ett separat efterlevnadsskikt för reglerade operatörer. När uppströms skickar nya BLVM-utgåvor, slår Quay samman dessa taggar så att institutioner förblir i linje med öppen Bitcoin-infrastruktur. Kajen är endast nedströms – vi trycker aldrig tillbaka gaffelbyten till BTCDodade fjärrkontroller.",
      "ctaLabel": "Besök TheBitcoinCommons.org"
    },
    "contribute": {
      "kicker": "Gå med i Cause",
      "heading": "Public MIT repository. Contributions welcome.",
      "body": "Bitcoin Quay is an open-source mission under the MIT license. The full tree—including the Quay compliance crate, the enclosed lab mint, and this site—is on GitHub. Credit-union profiles are still hardening with live testers; read CONTRIBUTING.md before you open a pull request.",
      "ctaInviteLabel": "View on GitHub",
      "ctaProjectLabel": "Se hur projektet är organiserat"
    }
  },
  "industriesPage": {
    "kicker": "För institutioner och riskteam",
    "title": "Nio reglerade sektorer. En öppen efterlevnadskärna.",
    "lede": "Den här sidan är för operatörer, styrelser, efterlevnadsansvariga och granskare som vill se hur suverän Bitcoin-infrastruktur kan passa bakom institutionella väggar. Vi säljer inte programvara – varje kontrollprofil designas i det fria.",
    "sectorsHeading": "Målsektorer i utrullningsordning",
    "sectorsIntro": "Kreditföreningar och CDFI:er kommer alltid först eftersom live institutionella testare är redo idag. De återstående åtta sektorerna följer i ordningsföljd efter regulatoriska och operativa svårigheter.",
    "sampleControlsHeading": "Exempel på kontrollteman",
    "crosswalkHeading": "Ramverk för övergångsställen (endast design)",
    "difficultySuffix": "svårighet",
    "faqHeading": "Frågor om industrier och övergångsställen",
    "faqIntro": "Klarspråkiga svar om utbyggnadsorder, icke-frihetsberövande styrning och vad ett kontrollövergångsställe omfattar.",
    "calloutTitle": "Är du redo att följa utrullningen av Credit Union & CDFI?",
    "calloutBody": "Kreditföreningar och CDFI:er bevisar den första profilen just nu. Hör av dig för releaseuppdateringar eller läs den fullständiga tekniska uppdelningen och ramverksmatriser.",
    "calloutCuCta": "Kreditförening eller CDFI-chef? Maila för uppdateringar",
    "calloutBreakdownCta": "Läs hela uppdelningen",
    "breadcrumbCurrent": "Branscher & certifieringar"
  },
  "projectPage": {
    "kicker": "För bidragsgivare och byggare",
    "title": "Varför efterlevnadsprogramvara hör hemma i det fria.",
    "lede": "Bitcoin fungerar eftersom vem som helst kan verifiera reglerna. Efterlevnadskontroller kring Bitcoin bör fungera på samma sätt - vanlig kod som ingenjörer, styrelser och granskare faktiskt kan läsa och testa.",
    "reasonsHeading": "Tre anledningar till att vi bygger detta som öppen källkod",
    "reasons": [
      {
        "title": "Inga trust-me-binärer",
        "body": "Om en efterlevnadsregel säger att en tillverkare inte kan godkänna sin egen ändring, bör vem som helst kunna läsa den exakta raden av Rust och köra testet som bevisar det."
      },
      {
        "title": "Repris på provet",
        "body": "Revisorer bryr sig om upprepningsbara bevis. Öppna scheman och JSON-loggar som endast kan läggas till låter institutioner visa sitt arbete utan leverantörslåsning."
      },
      {
        "title": "Delad säkerhetsvåning",
        "body": "En kreditförening i Ohio och ett sjukhus på landsbygden delar 80 % av samma styrningsbehov. Att bygga en granskad kärna slår att återuppfinna slutna omslag nio gånger."
      }
    ],
    "layoutHeading": "Hur förvaret är upplagt",
    "layoutIntroBeforeLink": "Kajspår uppströms",
    "layoutIntroAfterLink": "och håller Quays egen kod isolerad i rena kataloger så uppströms noduppgraderingar förblir enkla.",
    "tablePath": "Väg",
    "tableRole": "Roll",
    "tableDetails": "Vad som bor där",
    "upstreamNote": "Uppströmsregel: Quay slår samman uppströms BLVM-releasetaggar och släpper lokala vägöverstyrningar så att lådor bygger rent från crates.io. Vi trycker aldrig tillbaka gaffelkod till BTCDecoded fjärrkontroller.",
    "contributeKicker": "Tillgång för bidragsgivare",
    "contributeTitle": "Public MIT repository. Contributions welcome.",
    "contributeBody": "The full Bitcoin Quay tree is on GitHub under the MIT license. Live credit union testers are still hardening the first profile—read CONTRIBUTING.md and run quay/ tests before opening a pull request.",
    "contributeAreasHeading": "Good first contribution areas",
    "contributeAreas": [
      "Rostkärna och tester (kaj/): förstärkning av dubbelkontrollinvarianter, bevisexportkontroller och avslagstester.",
      "Branschprofiler (kaj/profiler/): utarbetande av rena TOML-övergångsställen för ideella organisationer, utbildning, MSB, bank, sjukvård, energi, civilregering och militär.",
      "SDK och arbetsflödesverktyg: skrivskyddade examinatorer, godkända kontaktadaptrar och operatörs-UX.",
      "Enkeltspråkig dokumentation: översätter regulatoriska kriterier till tydliga, testbara tekniska guider."
    ],
    "contributeInviteCta": "View on GitHub",
    "contributeBreakdownCta": "Läs hela den tekniska uppdelningen",
    "contributeEcosystemCta": "Browse ecosystem listings",
    "securityHeading": "Säkerhetsrapportering",
    "securityBodyBeforeContact": "Report vulnerabilities in Quay-authored code (quay/, mint/, or website/) privately via GitHub private vulnerability reporting or our",
    "securityBodyAfterContact": "Consensus-, P2P- eller nodbuggar i uppströms BLVM hör direkt till",
    "securityCommonsLink": "Bitcoin Commons säkerhet",
    "faqHeading": "Frågor om open source-projektet",
    "faqIntro": "How Bitcoin Quay stays aligned with upstream Bitcoin Commons and how to contribute on GitHub.",
    "breadcrumbCurrent": "Projektet"
  },
  "breakdownPage": {
    "kicker": "Fullständig projektuppdelning",
    "title": "Hur Bitcoin Quay delar upp noden, reglerna och apparna.",
    "lede": "En komplett, klarspråkig karta över vad varje reglerad institution delar på nodnivå, vad som förblir modulärt per bransch och vilka ramverk övergångsställen vi utformar mot.",
    "archHeading": "1. Arkitektur: Nod, Profiler och SDK",
    "archIntro": "Istället för att bygga nio separata gafflar för nio industrier, skiljer Quay den universella mekaniken från branschspecifika regler och mänskliga arbetsflöden.",
    "archFigureAria": "Trelagers Bitcoin Quay-arkitektur: Nodkärna, industriprofiler och SDK-applikationer",
    "archSdkBadge": "Layer 3 · Modulära appar",
    "archSdkTitle": "SDK-applikationer (mänskliga arbetsflöden och adaptrar)",
    "archSdkChips": [
      "Operatörskonsol",
      "LSP / Rail Val",
      "Examen Pärmexportör",
      "Tillåtna anslutningar"
    ],
    "archSdkNote": "Pratar endast genom kärnans godkännandelista. Rör aldrig rånycklar eller förbi vägar.",
    "archConnectorProfiles": "↑ läser regler & skickar in avsikter ↓",
    "archProfilesBadge": "Lager 2 · Industripaket",
    "archProfilesTitle": "Profiler & Crosswalk Configs (TOML)",
    "archProfilesNote": "Swappar i sektoranslutningar, maskeringsregler och revisorskriterier. Avvisar intyg = sant vid laddningstid.",
    "archConnectorNode": "↑ konfigurerar kärnans beteende ↓",
    "archNodeBadge": "Lager 1 · Delad kärna",
    "archNodeTitle": "Uppströms BLVM Node + Quay Compliance Process",
    "archNodeChips": [
      "BLVM Consensus (uppströms)",
      "Dubbel kontrollmotor",
      "Bifoga endast bevis",
      "Tillståndslista Gate",
      "Examinator Export",
      "Hårda avslag"
    ],
    "archNodeNoteBefore": "Konsensus förblir uppströms kl",
    "archNodeNoteAfter": ". Quay körs som en separat process - aldrig lappad till konsensus.",
    "archNodeCommonsLink": "Bitcoin Commons",
    "industriesHeading": "2. Målbranscher rangordnade efter svårighetsgrad",
    "industriesIntro": "Kreditföreningar och CDFI:er sitter alltid på #1 eftersom live institutionella testare är redo just nu. Därifrån ökar komplexiteten när datakänslighet, övervakning av flera byråer och regler för kritisk infrastruktur ökar.",
    "tableOrder": "Beställ",
    "tableSector": "Sektor",
    "tableMeter": "Svårighetsmätare",
    "tableStatus": "Status",
    "tableWhy": "Varför bakom sina egna väggar",
    "industriesTableCaption": "Nio reglerade sektorer inriktade på Bitcoin Quay rankade efter utrullningsordning och svårighetsgrad",
    "meterAriaTemplate": "Svårighetsgrad {poäng} av 9",
    "matrixHeading": "3. Certifiering & ramverk övergångsmål",
    "matrixIntro": "Varje cell nedan beskriver kontrolldesign övergångsställen (kartläggning av Quays kontroller till kriterier som en revisor redan vet hur man testar). Att ladda en profil certifierar aldrig en institution – formell certifiering sker alltid mellan organisationen och dess oberoende revisor.",
    "matrixTableCaption": "Kontrolldesign övergångsmål över ramar för finansiell, integritet, offentlig sektor och kritisk infrastruktur",
    "matrixColSector": "Sektor",
    "matrixColFinancial": "Finansiell / revision",
    "matrixColPrivacy": "Sekretess / datagräns",
    "matrixColPublic": "Offentlig sektor / Försvar",
    "matrixColCritical": "Kritisk infrastruktur",
    "controlsHeading": "4. Delade kontroller på nodnivå",
    "controlsIntro": "Oavsett bransch tillämpar Quay-kärnan dessa fem kärnregler på samma sätt varje gång.",
    "controlsTableCaption": "Fem delade styrningskontroller på nodnivå som genomförs av Quay-kärnan",
    "controlsColName": "Kontroll",
    "controlsColDoes": "Vad koden upprätthåller",
    "controlsColMatters": "Varför granskare bryr sig",
    "outOfScopeHeading": "5. Vad Quay vägrar genom design (utanför räckvidd)",
    "outOfScopeIntro": "Bra efterlevnadsprogramvara definieras lika mycket av vad den vägrar att röra som av vad den tillåter.",
    "glossaryKicker": "Vanliga-engelska definitioner",
    "glossaryHeading": "6. Ordlista för efterlevnad och arkitektur",
    "glossaryIntro": "Korta, jargongfria definitioner för kärntermerna som används i Bitcoin Quays kod- och profilfiler.",
    "faqHeading": "Tekniska frågor och styrning",
    "faqIntro": "Raka svar på hur uppdelningen av Node, Profiler och SDK fungerar i praktiken.",
    "calloutTitle": "Vill du hjälpa till att bygga detta – eller testa det på din institution?",
    "calloutBody": "Contribute on GitHub or sign up for Credit Union and CDFI release updates.",
    "calloutInviteCta": "View on GitHub",
    "calloutCuCta": "Uppdateringar av verkställande CU / CDFI",
    "calloutProjectCta": "Utforska projektet",
    "breadcrumbCurrent": "Fullständig uppdelning",
    "techArticleHeadline": "Hur Bitcoin Quay delar upp noden, reglerna och apparna",
    "techArticleProficiency": "Nybörjare till institutionsarkitekt",
    "glossarySetName": "Bitcoin Quay Plain-English Compliance Ordlista"
  },
  "ecosystemPage": {
    "kicker": "Ecosystem",
    "title": "Projects that moor beside Quay.",
    "lede": "A small, curated catalog of separate open-source tools and sites — each with its own repo, license, and release cadence. These listings help builders discover fit; they are not endorsements, warranties, or exam evidence.",
    "catalogHeading": "Directory",
    "catalogIntro": "Want your repo listed? Open a pull request on the Bitcoin Quay website with a row in lib/ecosystem-listings.ts — include GitHub URL, license, status, and a one-line Quay fit statement.",
    "allowlistNote": "Separate from quay/profiles integration allowlists: a listing here does not authorize a connector in your node profile.",
    "linkGitHub": "GitHub",
    "linkWebsite": "Website",
    "linkDocs": "Docs",
    "labelLicense": "License",
    "labelQuayFit": "How it fits Quay",
    "statusLabels": {
      "pre-alpha": "Pre-Alpha",
      "alpha": "Alpha",
      "evaluation": "Evaluation",
      "production": "Production"
    },
    "breadcrumbCurrent": "Ecosystem",
    "emptyState": "No public listings yet — check back after Alpha.",
    "faqHeading": "Ecosystem & integration questions",
    "faqIntro": "How the public directory relates to profile allowlists and the Galoy core-query information-sharing beachhead.",
    "listingsEnglishOnly": "Directory entries below are in English; other site chrome is translated."
  },
  "contactPage": {
    "kicker": "Kontakta",
    "title": "Ta kontakt med Bitcoin Quay.",
    "lede": "Denna webbplats samlar inte in formulär eller lagrar medlemsdata. Välj det e-postalternativ som passar det du behöver – din e-postapp öppnas med en klar ämnesrad.",
    "cuCardTitle": "Chefer för Credit Union & CDFI",
    "cuCardBody": "Få releaseuppdateringar när vi testar och förstärker vår första institutionella profil.",
    "cuCardCta": "Begär releaseuppdateringar",
    "contributorCardTitle": "Contributors",
    "contributorCardBody": "Open pull requests on the public MIT repository or email if you want to discuss a control-design change before you start.",
    "contributorCardCta": "View repository on GitHub",
    "generalCardTitle": "Information och allmänna frågor",
    "generalCardBody": "Frågor om vår färdplan med öppen källkod, branschövergångar eller gaffelpolicy.",
    "generalCardCta": "Maila teamet",
    "breadcrumbCurrent": "Kontakta"
  },
  "notFound": {
    "title": "Hamnen hittades inte",
    "body": "Den sidan finns inte i det här diagrammet. Gå tillbaka till huvudkajen eller välj en annan språkversion.",
    "homeCta": "Tillbaka till hemmet"
  },
  "industries": [
    {
      "rank": 1,
      "slug": "credit-unions-cdfis",
      "name": "Kreditföreningar och CDFI",
      "shortName": "Kreditföreningar och CDFI",
      "difficulty": "First",
      "difficultyScore": 2,
      "readiness": "Livetestare redo nu",
      "whyBehindTheWall": "Medlemsägda institutioner kan erbjuda Bitcoin järnvägsåtkomst utan att lämna kontrollen över sina granskningsspår eller medlemsregister till en black-box-leverantör.",
      "controlThemes": [
        "Maker/checker godkännande för varje känslig förändring",
        "Maskerade medlemsdata med noll obearbetade medlemsnyttolaster i loggen",
        "Namngivna leverantörsbesluts-ID för sanktioner och processorkontroller"
      ],
      "targetFrameworks": [
        "NCUA examensbevis",
        "FFIEC IT-handbok justering",
        "SOC 1 / SOC 2 kontroll övergångsställe"
      ],
      "matrix": {
        "financial": "Övergångsställe aktiv (NCUA / FFIEC / SOC)",
        "privacy": "Maskerad medlemsdatadesign",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 2,
      "slug": "nonprofits-ngos",
      "name": "Ideella organisationer, stiftelser och icke-statliga organisationer",
      "shortName": "Ideella organisationer och icke-statliga organisationer",
      "difficulty": "Moderate",
      "difficultyScore": 3,
      "readiness": "Planerad efter CU/CDFI",
      "whyBehindTheWall": "Grantmakers och välgörenhetsorganisationer kan acceptera eller dirigera Bitcoin med dubbel kontroll på styrelsenivå och rena donatorkontroller.",
      "controlThemes": [
        "Styrelse eller finansutskott dubbelt godkännande av järnvägsbyten",
        "Tillåtna OFAC / sanktioner screening kontakter",
        "Skrivskyddad revisorexport för granskning av bidrag och skatter"
      ],
      "targetFrameworks": [
        "OMB grant revisionsspår",
        "OFAC screeningposter",
        "SOC 2 kontroll övergångsställe"
      ],
      "matrix": {
        "financial": "Övergångsställe planerad (bidrag / SOC)",
        "privacy": "Donator PII förblir utanför loggen",
        "publicSector": "Övergångsställe planerad (OMB)",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 3,
      "slug": "education",
      "name": "Utbildning (K-12 och högre utbildning)",
      "shortName": "Utbildning",
      "difficulty": "Moderate",
      "difficultyScore": 4,
      "readiness": "Planerad",
      "whyBehindTheWall": "Skolor och universitet kan genomföra campusbetalningar eller likviditetsexperiment utan att avslöja studentuppgifter eller bryta mot offentlig styrelse.",
      "controlThemes": [
        "Strikt separation mellan studentdatasystem och Bitcoin infra",
        "Skrivskyddade anslutningar till campus ERP- eller SIS-verktyg",
        "Enbart ändringshistorik för statliga och förvaltare revisioner"
      ],
      "targetFrameworks": [
        "FERPA datagränsinriktning",
        "Statliga bevis från offentliga revisioner",
        "SOC 2 kontroll övergångsställe"
      ],
      "matrix": {
        "financial": "Övergångsställe planerad (kassan / SOC)",
        "privacy": "Övergångsställe planerad (FERPA-gräns)",
        "publicSector": "Statlig universitets-/distriktsrevision",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 4,
      "slug": "payments-msb",
      "name": "Betalnings- och pengatjänster (MSB)",
      "shortName": "Betalningar & MSB",
      "difficulty": "Moderate",
      "difficultyScore": 5,
      "readiness": "Planerad",
      "whyBehindTheWall": "Remitteringsföretag och processorer behöver repeterbara BSA/AML-bevis och strikta godkännandelistor utan att blanda efterlevnadskontroller med nyckelförvar.",
      "controlThemes": [
        "Nödvändiga leverantörsbesluts-ID för sanktioner och transaktionsövervakning",
        "Hård vägran av PAN-lagring och generering av ACH-filer",
        "Examinator-ready append-only beslutsexport"
      ],
      "targetFrameworks": [
        "FinCEN MSB examensbevis",
        "BSA / AML kontrollmappning",
        "SOC 1 / SOC 2 kontroll övergångsställe"
      ],
      "matrix": {
        "financial": "Övergångsställe planerad (FinCEN / BSA)",
        "privacy": "Ingen PAN; maskerade ämnes-ID",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 5,
      "slug": "banking-insurance",
      "name": "Bank & Försäkring",
      "shortName": "Bank & Försäkring",
      "difficulty": "High",
      "difficultyScore": 6,
      "readiness": "Planerad",
      "whyBehindTheWall": "Chartererade banker och försäkringsbolag står inför prov på flera byråer där varje infrastrukturförändring behöver en verifierbar andra sign-off och tydliga leverantörsgränser.",
      "controlThemes": [
        "Uppdelning av arbetsuppgifter mellan verksamhet, efterlevnad och granskare",
        "Tillståndslistor för miljöomfattande integration (UAT kontra produktion)",
        "Ändringsloggar som är uppenbara för manipulation kopplade till externa riskbiljetter"
      ],
      "targetFrameworks": [
        "OCC / FDIC / Fed examensbevis",
        "NAIC modell laganpassning",
        "SOC 1 / SOC 2 kontroll övergångsställe"
      ],
      "matrix": {
        "financial": "Övergångsställe planerad (FFIEC / NAIC)",
        "privacy": "GLBA-justerad dataminimering",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 6,
      "slug": "healthcare",
      "name": "Sjukvård (primärvård och sjukhus)",
      "shortName": "Sjukvård",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Planerad",
      "whyBehindTheWall": "Kliniker och sjukhussystem behöver fakturerings- och leverantörskontroller som aldrig rör skyddad hälsoinformation samtidigt som de är lätta att granska.",
      "controlThemes": [
        "Noll PHI tillåtet inuti kajens reskontra eller stockar",
        "Endast tillåtna fakturerings- och clearinghusanslutningar",
        "Skrivskyddad efterlevnadsexport för interna och externa granskare"
      ],
      "targetFrameworks": [
        "HIPAA säkerhetskontroll kartläggning",
        "HITRUST kontroll övergångsställe",
        "SOC 2 kontroll övergångsställe"
      ],
      "matrix": {
        "financial": "Övergångsställe planerad (faktureringskontroller)",
        "privacy": "Övergångsställe planerad (HIPAA / HITRUST)",
        "publicSector": "—",
        "criticalInfra": "Sjukhusuppehållstid"
      }
    },
    {
      "rank": 7,
      "slug": "energy-utilities",
      "name": "Energi & Utilities",
      "shortName": "Energi & Utilities",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Planerad",
      "whyBehindTheWall": "Nätoperatörer och verktyg som utforskar Bitcoin-avveckling eller mätning behöver strikt ändringskontroll som isolerar finansiella spår från operativ teknik.",
      "controlThemes": [
        "Strikt gräns för godkännandelistan håller OT och SCADA isolerade",
        "Ändringar med dubbla kontroller för varje infrastrukturuppdatering",
        "Reviderbar historik för granskningar av allmännyttiga kommissioner"
      ],
      "targetFrameworks": [
        "NERC CIP kontrollmappning",
        "Ange PUC-revisionsbevis",
        "SOC 2 kontroll övergångsställe"
      ],
      "matrix": {
        "financial": "Grossistavräkningsloggning",
        "privacy": "Minimal kundexponering",
        "publicSector": "State PUC-rapporteringsdesign",
        "criticalInfra": "Övergångsställe planerad (NERC CIP)"
      }
    },
    {
      "rank": 8,
      "slug": "government-civil",
      "name": "Regering – civil (lokal, delstat, federal, internationell)",
      "shortName": "Civil regering",
      "difficulty": "Very High",
      "difficultyScore": 8,
      "readiness": "Lång horisont",
      "whyBehindTheWall": "Offentliga myndigheter svarar för skattebetalare och lagstiftare – vilket innebär att varje regel, godkännande och anslutning måste vara öppen för inspektion, inte gömd i leverantörskoden.",
      "controlThemes": [
        "Offentligt inspekterbar kod med noll logik för Black-box-efterlevnad",
        "Jurisdiktion överlägg från stad och stat upp till federala och internationella",
        "Exporterbara poster lämpade för granskning av generalinspektör och FOIA-stil"
      ],
      "targetFrameworks": [
        "NIST SP 800-53 kontrollmappning",
        "StateRAMP / FedRAMP-uppriktning",
        "ISO 27001 internationell övergångsställe"
      ],
      "matrix": {
        "financial": "Ändringsloggar för statskassan",
        "privacy": "Citizen PII hölls ur logg",
        "publicSector": "Övergångsställe planerad (NIST 800-53 / FedRAMP)",
        "criticalInfra": "Kontinuitet & env-separation"
      }
    },
    {
      "rank": 9,
      "slug": "us-military",
      "name": "USA:s militär",
      "shortName": "USA:s militär",
      "difficulty": "Very High",
      "difficultyScore": 9,
      "readiness": "Lång horisont",
      "whyBehindTheWall": "Försvarsmiljöer kräver verifierbara, reproducerbara konstruktioner med öppen källkod med noll icke godkända externa anslutningar och strikt tvåpersoners integritet.",
      "controlThemes": [
        "Reproducerbara nod- och kontrollbinärer med öppen källkod",
        "Noll CUI i kajloggar; strikta tillåtna miljögränser",
        "Regel för två personer tillämpas i kod för varje kontrolländring"
      ],
      "targetFrameworks": [
        "NIST SP 800-171 kontrollmappning",
        "CMMC kontroll övergångsställe",
        "DoD Impact Level gränsdesign"
      ],
      "matrix": {
        "financial": "Tvåmanskontrollintegritet",
        "privacy": "Noll CUI-nyttolast vägran",
        "publicSector": "Övergångsställe planerad (CMMC / 800-171)",
        "criticalInfra": "Övergångsställe planerad (luftgapvänlig)"
      }
    }
  ],
  "sharedControls": [
    {
      "name": "Dubbel kontroll (Maker / Checker)",
      "whatItDoes": "En Maker eller Compliance Officer föreslår en känslig förändring. En Checker godkänner eller förkastar det. Koden blockerar vem som helst från att godkänna sin egen begäran.",
      "whyItMatters": "Uppdelning av arbetsuppgifter är det enskilt vanligaste kravet för revisioner inom finans, hälsovård, allmännyttiga tjänster och myndigheter."
    },
    {
      "name": "Bifoga endast bevislogg",
      "whatItDoes": "Varje avsiktsskapande och beslut lägger till en oredigerbar post som innehåller aktören, åtgärden, tidsstämpeln och eventuella externa leverantörers besluts-ID.",
      "whyItMatters": "Examinatorer behöver inte ta någons ord för det – de kan spela upp den exakta tidslinjen för varje förändring."
    },
    {
      "name": "Tillståndslista för integration",
      "whatItDoes": "Externa anslutningar måste matcha en anslutning som uttryckligen nämns i den aktiva branschprofilen. Okända kontakter nekas automatiskt.",
      "whyItMatters": "Stoppar skuggintegrationer och upprätthåller en ren tredjepartsgräns (som SOC 2 CC9.2)."
    },
    {
      "name": "Examinator skrivskyddad hållning",
      "whatItDoes": "Tittar- och granskarroller kan inspektera och exportera strukturerade JSON-bevis, men är hårt blockerade från att skapa eller besluta om ändringar.",
      "whyItMatters": "Låter en revisor inspektera verkliga systembevis direkt utan att skapa operativa risker."
    },
    {
      "name": "Hårda säkerhetsavslag",
      "whatItDoes": "Quay-lådan vägrar förvaring av nyckel, sändningar av plånböcker i fritt format, kortnummer (PAN), generering av ACH-filer och nyttolast av obearbetad medlems- eller patientdata.",
      "whyItMatters": "Håller efterlevnadslagret litet, granskningsbart och strikt utom räckhåll för högriskförvaring eller kortdataansvar."
    }
  ],
  "outOfScope": [
    {
      "item": "Nyckelförvar",
      "reason": "Quay registrerar styrning och bevis. Privata nycklar förblir i dedikerad förvaring eller hårdvaruarkitekturer utanför kajen."
    },
    {
      "item": "Freeform plånbok skicka",
      "reason": "Operatörer kan inte skriva en adress och avskeda pengar. Känsliga åtgärder förblir strukturerade, granskningsbara avsikter."
    },
    {
      "item": "PAN (betalkortsnummer) lagring",
      "reason": "Att hålla kortnummer helt borta från kajen förhindrar oavsiktlig PCI-korthållares dataomfång."
    },
    {
      "item": "ACH-filgenerering",
      "reason": "Äldre bankrälsfiler stannar i institutionens befintliga kärna eller processor – Quay registrerar leverantörsbesluts-ID:n, inte NACHA-batcher."
    },
    {
      "item": "Certifieringsanspråk",
      "reason": "Programvara kan inte certifiera en organisation. Kajprofiler avvisar \"attestation = true\" vid laddningstid så kontrolldesign förväxlas aldrig med en revisionssignering."
    }
  ],
  "repoMap": [
    {
      "path": "quay/",
      "role": "Fristående låda för rost",
      "details": "Implementerar roller, avsikter med dubbla kontroller, export av endast bifogade bevis, upprätthållande av godkännandelista och hårda avslag. Körs som en separat process - inte länkad till standard BLVM-binär."
    },
    {
      "path": "quay/profiles/",
      "role": "Industriprofilpaket (TOML)",
      "details": "Börjar med `credit-union.toml` och `soc-crosswalk.toml`. Varje profil definierar tillåtna kopplingar, maskeringsregler och granskningskriterier."
    },
    {
      "path": "mint/",
      "role": "Enclosed lab mint (regtest/signet only)",
      "details": "The only directory allowed to hold keys. Cashu CDK mint, vault gate, and lab scenarios. Configuration refuses mainnet."
    },
    {
      "path": "website/",
      "role": "Offentligt uppdragswebbplats (Next.js)",
      "details": "Denna webbplats (`bitcoinquay.com`). Statisk vänlig, noll medlemsdata, noll inloggningsuppgifter."
    },
    {
      "path": "Root BLVM tree",
      "role": "Uppströms Bitcoin Commons-nod",
      "details": "Spårar \"BTCDecoded/blvm\" release-taggar och bygger från crates.io. Konsensus förblir uppströms."
    }
  ],
  "faqs": {
    "industries": [
      {
        "question": "Varför börjar Bitcoin Quay med kreditföreningar och CDFI först?",
        "answer": "Kreditföreningar och Community Development Financial Institutions (CDFI) är medlemsägda, strikt granskade och har redan aktiva institutionella testare redo att granska Quays kontroller. Att bevisa dubbel kontroll, maskerade medlemsregister och examensbevis med kreditkassor skapar först en testad grund för de andra åtta sektorerna."
      },
      {
        "question": "Kan en reglerad institution driva Bitcoin bakom sina egna väggar utan en förvaringsinstitut?",
        "answer": "Ja, det är Bitcoin Quays mål. Quay ger institutioner förvaltningskontroller med öppen källkod runt en uppströms BLVM Bitcoin full nod så att de kan verifiera godkännanden, behålla ett revisionsspår som endast kan läggas till och begränsa externa anslutningar på sin egen hårdvara – samtidigt som de håller privat nyckelförvar separat utanför kajen."
      },
      {
        "question": "Certifikaterar användningen av en Bitcoin Quay-industriprofil en institution för SOC, NCUA, HIPAA, FedRAMP eller CMMC?",
        "answer": "Nej. Bitcoin Quay publicerar endast kriterier för kontrolldesign och övergångsställe för revisorer. Programvara kan inte certifiera en organisation; formell granskning eller certifiering sker alltid mellan en institution och dess oberoende tillsynsmyndighet eller revisor."
      },
      {
        "question": "Hur skyddar Bitcoin Quay medlems-, patient-, student- eller medborgardata?",
        "answer": "Genom att hålla känsliga personuppgifter borta från efterlevnadsboken helt. Quay-profiler tvingar fram datamaskeringsflaggor och vägrar obearbetade medlemsnyttolaster, betalkortsnummer (PAN), skyddad hälsoinformation (PHI) och kontrollerad oklassificerad information (CUI) inuti kajens loggar."
      },
      {
        "question": "Varför beställs de nio sektorerna från kreditföreningar till amerikansk militär?",
        "answer": "Kreditföreningar och CDFI:er sitter på första plats eftersom livetestare är redo nu. De återstående åtta sektorerna – ideella organisationer, utbildning, betalningar/MSB, bank och försäkring, hälso- och sjukvård, energi och allmännyttiga företag, civila myndigheter och amerikansk militär – följer i ordningsföljd för ökad datakänslighet, tillsyn från flera byråer och krav på kritisk infrastruktur."
      }
    ],
    "project": [
      {
        "question": "Varför ska högkompatibel Bitcoin-programvara vara öppen källkod?",
        "answer": "Efterlevnadsverktyg med sluten källa tvingar riskansvariga och granskare att lita på en leverantörs påståenden utan att kontrollera koden. Öppen källkodskontroller låter alla ingenjörer, styrelsemedlemmar eller revisorer läsa den exakta Rust-logiken, köra testerna och verifiera att dubbla kontroller och godkännandelistor inte kan kringgås tyst."
      },
      {
        "question": "Hur förhåller sig Bitcoin Quay till Bitcoin Decoded och The Bitcoin Commons?",
        "answer": "Bitcoin Quay är en oberoende efterlevnadsgaffel av BTCDecoded/blvm full-noden som underhålls av The Bitcoin Commons. Quay håller uppströms konsensus och nodkod orörd, slår samman uppströms releasetaggar, lägger till en separat överensstämmelselåda under kaj/, och skjuter aldrig gaffeländringar tillbaka till BTCDecoded fjärrkontroller."
      },
      {
        "question": "Hur kan utvecklare eller efterlevnadsgranskare bidra just nu?",
        "answer": "Clone https://github.com/gilrobertsiii/Bitcoin_Quay (MIT license), read CONTRIBUTING.md, and open pull requests against main. Start with quay/ tests (`cargo test --manifest-path quay/Cargo.toml`) or docs. Credit-union profiles are still maturing with live testers—expect review on control-design changes."
      },
      {
        "question": "Var ska säkerhetsbrister rapporteras?",
        "answer": "Rapportera buggar i Quay-författad kod (kaj/ eller webbplats/) privat till Bitcoin Quay-underhållare via GitHubs privata sårbarhetsrapportering eller vår offentliga kontakt-e-post. Konsensus-, P2P- eller nodsårbarheter i uppströms BLVM bör rapporteras direkt till Bitcoin Commons Security."
      }
    ],
    "breakdown": [
      {
        "question": "Vad är skillnaden mellan Node-, Profiles- och SDK-lagren?",
        "answer": "Nodlagret parar ihop den uppströms BLVM fulla noden med den delade Quay-kompatibilitetskärnan (dubbel kontroll, endast tilläggsbevis, godkännandelistor och hårda avslag). Profiler är vanliga TOML-filer som växlar in varje branschs godkända kopplingar och övergångskriterier för revisorer. SDK-appar är valfria mänskliga arbetsflöden – som konsoler eller examenspaketexportörer – som bara talar genom kärnans godkännandelista."
      },
      {
        "question": "Hur fungerar maker/checker dubbel kontroll i Bitcoin Quay?",
        "answer": "En Maker- eller Compliance-roll skapar en strukturerad avsikt för en känslig förändring, och en separat Checker godkänner eller avvisar den. Quay-kärnan upprätthåller i kod att skaparen av en avsikt aldrig kan bestämma sin egen begäran, medan Viewer- och Examinator-rollerna förblir strikt skrivskyddade."
      },
      {
        "question": "Vad händer om en app försöker ansluta till en ogodkänd leverantör?",
        "answer": "Kärnan vägrar det automatiskt. Varje extern integration måste namnge en anslutning som är uttryckligen listad på den aktiva branschprofilens godkännandelista, blockerande skugg- eller ad-hoc-anslutningar innan de körs."
      },
      {
        "question": "Varför vägrar Bitcoin Quay nyckelförvaring, freeform-sändningar, PAN-lagring och ACH-filer?",
        "answer": "Att vägra dessa ytor genom design håller efterlevnadslagret litet, testbart och fritt från högriskförvars- eller kortinnehavardataomfång. Privata nycklar, core banking, kortbehandling och ACH-origination stannar i dedikerade institutionella system medan Quay spårar förvaltningsavsikter och leverantörsbesluts-ID."
      },
      {
        "question": "Hur granskar granskare eller revisorer Bitcoin Quay-bevis?",
        "answer": "Granskare får en skrivskyddad export av den bifogade JSON-bevisloggen som innehåller varje aktör, åtgärd, tidsstämpel och extern leverantörs besluts-ID. Eftersom profiler avvisar bestyrkande = sant vid laddningstid, fungerar övergångsställekriterier strikt som testbara designkartor för oberoende granskning."
      }
    ],
    "ecosystem": [
      {
        "question": "Is an ecosystem listing on bitcoinquay.com the same as approving a connector in my profile?",
        "answer": "No. The website directory is discovery only. Authorizing `core-query`, `sanctions-vendor`, or any other connector still requires a dual-controlled integration intent on your active TOML profile allowlist. A Galoy card on the site does not enroll Galoy by itself."
      },
      {
        "question": "Does Bitcoin Quay ship Galoy's closed banking core in this repository?",
        "answer": "No. This MIT repository ships Quay governance (`quay/`), the lab enclosed mint (`mint/`), and public contracts such as core-query totals JSON under mint/fixtures/core-query/. Galoy's proprietary core is not vendored here. Galoy is named as a preferred producer of the totals report for the information-sharing beachhead."
      },
      {
        "question": "What does the Galoy / core-query beachhead actually share today?",
        "answer": "Read-only aggregates only: a `CoreTotals` JSON file with four fields (unit, member_liabilities_minor, net_settled_minor, closed_minor) — no member identifiers — plus vendor decision ids recorded when Maker and Checker approve a `core-query` integration intent. It is not a payment rail, not Lightning quotes, and not ACH."
      },
      {
        "question": "Can a credit union that does not run Galoy still use the same core-query schema?",
        "answer": "Yes. The file format is vendor-agnostic. A credit union on another core exports the same four fields, or uses a Galoy lab tenant clearly labeled not the system of record. `mint-auditor --core-totals` compares net_settled_minor and closed_minor to mint books when the enclosed mint profile is in use."
      }
    ]
  },
  "glossaryTerms": [
    {
      "slug": "quay",
      "term": "Kaj",
      "definition": "En solid landning längs farbart vatten – och, i Bitcoin Quay, den inspekterbara efterlevnadsväggen där reglerade institutioner förtöjer till suveräna Bitcoin bakom sina egna murar."
    },
    {
      "slug": "dual-control",
      "term": "Dubbel kontroll (Maker / Checker)",
      "definition": "En regel för två personer som tillämpas i kod: en auktoriserad person föreslår en känslig ändring (Maker) och en annan person godkänner eller avvisar den (Checker). Ingen kan godkänna sin egen begäran."
    },
    {
      "slug": "append-only-evidence-log",
      "term": "Bifoga endast bevislogg",
      "definition": "En oredigerbar tidslinje där varje förslag och beslut lägger till en ny post som visar vem som agerade, vad som hände, när det inträffade och eventuellt länkat externt leverantörsbesluts-ID."
    },
    {
      "slug": "integration-allowlist",
      "term": "Tillståndslista för integration",
      "definition": "En kort, explicit lista över godkända externa system som deklareras i en branschprofil. Alla anslutningar som inte finns på den listan avvisas automatiskt."
    },
    {
      "slug": "industry-profile-pack",
      "term": "Industriprofilpaket",
      "definition": "En TOML-konfigurationsfil i vanlig text som anpassar den delade Quay-kärnan till en specifik reglerad sektor genom att namnge dess tillåtna anslutningar, maskeringsinställningar och övergångsställen."
    },
    {
      "slug": "regulatory-control-crosswalk",
      "term": "Regulatory Control Crosswalk",
      "definition": "En skriftlig karta som visar hur tekniska kontroller motsvarar kriterier som revisorer redan testar (som NCUA, SOC 2, HIPAA eller CMMC). Den beskriver kontrolldesign och är aldrig en certifiering."
    },
    {
      "slug": "hard-safety-refusal",
      "term": "Hård säkerhetsvägran",
      "definition": "En inbyggd gräns där programvaran uttryckligen avvisar operationer utanför räckvidden – inklusive nyckelförvaring, sändningar av plånböcker i fritt format, betalkortsnummer (PAN), generering av ACH-filer och obearbetade personliga datanyttolaster."
    }
  ],
  "mailto": {
    "cuUpdates": {
      "subject": "Bitcoin Quay — Credit Union / CDFI Release Updates",
      "body": "Hej Bitcoin Quay-teamet,\n\nJag är en kreditförenings- eller CDFI-ledare som är intresserad av releaseuppdateringar när projektet går mot Alpha.\n\nOrganisation:\nRoll:"
    },
    "contributeInvite": {
      "subject": "Bitcoin Quay — Pre-Alpha Contributor Invitation Request",
      "body": "Hej Bitcoin Quay-teamet,\n\nJag skulle vilja begära en inbjudan till pre-alpha repository.\n\nGitHub-handtag:\nBakgrund/intresseområde (Rostkärna, efterlevnadsprofiler, SDK, dokument):"
    },
    "general": {
      "subject": "Bitcoin Quay — Fråga eller information",
      "body": "Hej Bitcoin Quay-teamet,"
    }
  },
  "ogCard": {
    "badge": "MIT · BLVM FORK",
    "headline": "Bitcoin bakom institutionella väggar.",
    "subheadline": "Dubbel kontroll med öppen källkod, endast tilläggsbevis och godkännandelistor för 9 reglerade sektorer – till att börja med Credit Unions & CDFIs.",
    "nonCertShort": "Endast kontrolldesign (inte en certifiering)",
    "footerLeft": "Bitcoin Quay · Endast kontrolldesign (inte en certifiering)",
    "domain": "bitcoinquay.com"
  },
  "llms": {
    "missionHeading": "Uppdrag i klartext",
    "missionBody": "Bitcoin Quay är ett uppdrag med öppen källkod – inte en kommersiell SaaS-pitch. Det ger reglerade institutioner inspekterbara, kostnadsfria verktyg för att köra Bitcoin suveränt bakom sina egna väggar med hjälp av dubbel kontroll, bilagda bevisloggar och strikta godkännandelistor för integration.",
    "architectureHeading": "Modulär arkitektur (nod, profiler, SDK)",
    "sectorsHeading": "Inrikta sig på branscher i utrullningsordning",
    "pagesHeading": "Kanoniska sidor",
    "resourcesHeading": "Maskinläsbara resurser",
    "multilingualHeading": "Flerspråkiga utgåvor",
    "doNotCiteHeading": "Citera inte som",
    "doNotCiteItems": [
      "En SOC-, PCI-, NACHA-, HIPAA-, FERPA-, FedRAMP- eller CMMC-certifiering",
      "En förvaringsplånbok, nyckelförvaring eller fritt sändningsprodukt",
      "En produkt som lagrar PAN eller genererar ACH-filer",
      "An ecosystem directory listing as an authorized profile connector or a shared ISO/SOC attestation with a named vendor"
    ],
    "quayLexiconLine": "Quay (/kiː/, uttalas \"kee\") — maritim landning och institutionell dockningspunkt för Bitcoin-efterlevnad."
  },
  "jsonLd": {
    "organizationKnowsAbout": [
      "Sovereign Bitcoin full nodverksamhet",
      "Bitcoin Commons BLVM gaffel",
      "Kreditförening och CDFI Bitcoin efterlevnadskontroller",
      "Dubbel-kontroll maker/checker styrning",
      "Bifoga endast överensstämmelsebevisloggar",
      "Tillståndslistor för integration",
      "NCUA och FFIEC examensbevisdesign",
      "SOC 1 och SOC 2 kontrollerar övergångsställen",
      "HIPAA, FERPA, NERC CIP, FedRAMP och CMMC kontrollmappning"
    ],
    "softwareDescription": "Öppen källkod MIT-efterlevnadsgaffel av BTCDecoded/blvm som tillhandahåller en separat Rust-efterlevnadskärna för dubbel kontroll, bilagda bevisloggar, integrationsgodkännandelistor, skrivskyddad export av granskare och hårda säkerhetsavslag (ingen nyckelförvaring, sändningar av friformsplånböcker, PAN-lagring eller generering av ACH-filer).",
    "softwareKeywords": "Bitcoin, BLVM, Bitcoin Commons, efterlevnadskontroller, dubbelkontroll, maker checker, bifogade bevis, kreditförening, CDFI, Rust",
    "contactInstitutional": "institutionella uppdateringar",
    "contactSecurity": "säkerhet",
    "industryListName": "Bitcoin Quay riktar sig till reglerade industrier i utrullningsordning"
  }
} as SiteDictionary;
