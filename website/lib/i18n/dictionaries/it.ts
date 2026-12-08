import type { SiteDictionary } from "@/lib/i18n/types";

export const itDictionary: SiteDictionary = {
  "locale": "it",
  "siteTagline": "Controlli di conformità open source per Bitcoin sovrani dietro le mura istituzionali.",
  "description": "Bitcoin Quay è un fork open source del nodo BLVM di Bitcoin Commons. Offre alle industrie ad alta conformità, a partire dalle cooperative di credito e dai CDFI, i controlli aperti di cui hanno bisogno per gestire Bitcoin in modo sovrano dietro le proprie mura.",
  "nonCertificationNotice": "Solo progettazione del controllo. Bitcoin Quay è in fase di sviluppo attivo, non è destinato ai dati dei membri della produzione o dei clienti e non è una certificazione SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP o CMMC.",
  "difficultyLabels": {
    "First": "Primo",
    "Moderate": "Moderato",
    "High": "Alto",
    "Very High": "Molto alto"
  },
  "shell": {
    "skipLink": "Passa al contenuto principale",
    "wordmarkBitcoin": "BITCOIN",
    "wordmarkQuay": "QUAY",
    "nav": {
      "home": "Casa",
      "industries": "Industrie",
      "project": "Project",
      "ecosystem": "Ecosystem",
      "breakdown": "Guasto",
      "contact": "Contatto"
    },
    "footBrand": "Licenza del MIT. Fork di conformità indipendente di BTCDecoded/blvm. L'accesso dei contributori alla versione pre-Alpha è solo su invito; open source pubblico su Alpha.",
    "footNotice": "Solo progettazione del controllo. Bitcoin Quay è in fase di sviluppo attivo, non è destinato ai dati dei membri della produzione o dei clienti e non è una certificazione SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP o CMMC.",
    "footLinks": {
      "industries": "Industrie",
      "project": "Project",
      "ecosystem": "Ecosystem",
      "breakdown": "Guasto",
      "contact": "Contatto",
      "commons": "I beni comuni di Bitcoin",
      "sitemap": "Mappa del sito",
      "llms": "Riepilogo LLM"
    }
  },
  "switcher": {
    "heroAriaLabel": "Edizioni nella lingua del sito",
    "heroLabel": "13 lingue",
    "headerAriaLabel": "Scegli la lingua",
    "headerMenuId": "menu-lang-intestazione",
    "footerAriaLabel": "Directory delle lingue"
  },
  "breadcrumbs": {
    "ariaLabel": "Pangrattato",
    "home": "Casa"
  },
  "faqSection": {
    "kicker": "Domande e risposte",
    "defaultHeading": "Domande comuni",
    "defaultIntro": "Risposte dirette in un inglese semplice, in linea con la nostra documentazione di progettazione dei controlli."
  },
  "routes": {
    "home": {
      "key": "home",
      "path": "/",
      "navLabel": "Casa",
      "title": "Bitcoin Quay: controlli aperti per Bitcoin sovrano",
      "ogTitle": "Bitcoin dietro le mura istituzionali: controlli aperti per Bitcoin sovrano",
      "description": "Bitcoin Quay è un fork open source del nodo BLVM di Bitcoin Commons. Offre alle industrie ad alta conformità, a partire dalle cooperative di credito e dai CDFI, i controlli aperti di cui hanno bisogno per gestire Bitcoin in modo sovrano dietro le proprie mura.",
      "keywords": [
        "Bitcoin Quay",
        "Conformità sovrana al Bitcoin",
        "governance Bitcoin open source",
        "Bitcoin dietro i muri istituzionali",
        "Forcella di conformità BLVM",
        "Forcella Bitcoin Commons",
        "Nodo Bitcoin della cooperativa di credito",
        "Infrastruttura CDFI Bitcoin",
        "approvazioni Bitcoin a doppio controllo"
      ],
      "sitemapPriority": 1,
      "changeFrequency": "weekly"
    },
    "industries": {
      "key": "industries",
      "path": "/industries",
      "navLabel": "Industrie",
      "title": "Industrie e certificazioni",
      "ogTitle": "Nove settori ad alta conformità su un kernel Bitcoin aperto",
      "description": "Esplora i nove settori regolamentati a cui si rivolge Bitcoin Quay, a partire dalle cooperative di credito e CDFI, oltre ai controlli incrociati per NCUA, SOC, FERPA, FinCEN, HIPAA, NERC CIP, FedRAMP e CMMC. Solo progettazione del controllo.",
      "keywords": [
        "Bitcoin per le cooperative di credito",
        "Infrastruttura CDFI Bitcoin",
        "Prova dell'esame NCUA Nodo Bitcoin",
        "governance senza scopo di lucro di Bitcoin",
        "confine FERPA Bitcoin dell'istruzione",
        "Controlli di conformità MSB FinCEN Bitcoin",
        "assicurazione bancaria Bitcoin dual control",
        "attraversamento pedonale di controllo Bitcoin HIPAA sanitario",
        "energia NERC CIP Bitcoin governance",
        "Mappatura del controllo Bitcoin del governo FedRAMP CMMC"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "project": {
      "key": "project",
      "path": "/project",
      "navLabel": "Project",
      "title": "Il progetto",
      "ogTitle": "Perché il software Bitcoin ad alta conformità deve essere scoperto",
      "description": "Perché i controlli Bitcoin regolamentati dovrebbero essere open source, in che modo il repository Bitcoin Quay tiene traccia di BTCDecoded/blvm sotto la licenza MIT e come unirsi a Pre-Alpha prima dell'Alpha pubblica.",
      "keywords": [
        "software di conformità open source",
        "Cassa di conformità Rust Bitcoin",
        "Forcella BLVM di Bitcoin Commons",
        "codice del registro di controllo a doppio controllo",
        "Conformità Bitcoin con licenza MIT",
        "prove di esami finanziari open source",
        "contribuire a Bitcoin Quay"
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
      "navLabel": "Guasto",
      "title": "Analisi completa",
      "ogTitle": "Nodo, profili e SDK: analisi tecnica completa di Bitcoin Quay",
      "description": "Analisi completa dell'architettura di Bitcoin Quay: kernel dei nodi, profili di settore TOML e app SDK, classifiche di difficoltà a nove settori, matrice crosswalk del framework, controlli condivisi, rifiuti rigidi e glossario.",
      "keywords": [
        "controllore del creatore Governance di Bitcoin",
        "registro delle prove di sola aggiunta",
        "Lista consentita per l'integrazione di Bitcoin",
        "architettura SDK dei profili dei nodi",
        "esportazione Bitcoin di sola lettura dell'esaminatore",
        "SOC 1 SOC 2 Passaggio pedonale di Bitcoin",
        "livello di conformità Bitcoin non custodito",
        "BLVM processo di conformità separato"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "contact": {
      "key": "contact",
      "path": "/contact",
      "navLabel": "Contatto",
      "title": "Contatto",
      "ogTitle": "Contatta Bitcoin Quay: aggiornamenti CU/CDFI e inviti Pre-Alpha",
      "description": "Raggiungi Bitcoin Quay via e-mail per aggiornamenti sulle versioni di Credit Union e CDFI, inviti ai contributori Pre-Alpha o briefing istituzionali. Nessuna memorizzazione di moduli o dati dei membri.",
      "keywords": [
        "Aggiornamenti sul rilascio di Credit Union Bitcoin",
        "Aggiornamenti pilota CDFI Bitcoin",
        "Invito a collaborare con Bitcoin Quay",
        "briefing istituzionale su Bitcoin",
        "Contatto Bitcoin Quay"
      ],
      "sitemapPriority": 0.6,
      "changeFrequency": "monthly"
    }
  },
  "constellation": {
    "ariaLabel": "Puntare ai settori ad alta conformità in ordine di implementazione, a partire dalle cooperative di credito e dai CDFI",
    "tag": "Costellazione di lancio",
    "meta": "9 settori regolamentati · #1 live tester pronto",
    "core": "BLVM + KERNEL DI BANCHINA",
    "firstTierLabel": "Primi · tester dal vivo"
  },
  "lexicon": {
    "sectionAriaLabel": "Quay: voce del dizionario",
    "kicker": "Etimologia e significato",
    "headword": "quay",
    "pronunciationCue": "pronunciato \"kee\" (fa rima con chiave)",
    "partOfSpeech": "sostantivo · marittimo",
    "originNote": "Antico francese kai · Celtico cai",
    "senseMaritimeTag": "marittimo",
    "senseMaritime": "Un solido approdo in pietra o cemento costruito lungo l'acqua navigabile dove le navi attraccano in sicurezza per caricare e scaricare.",
    "senseInstitutionalTag": "Bitcoin Quay",
    "senseInstitutional": "Il solido approdo alla conformità in cui le istituzioni regolamentate si ancorano alla rete aperta Bitcoin in modo sicuro dietro le proprie mura.",
    "caption": "Il mare aperto rimane a monte presso The Bitcoin Commons (BTCDecoded/blvm); la banchina è il muro del porto ispezionabile che la tua commissione e gli esaminatori possono verificare.",
    "institutionalDescription": "Il solido approdo alla conformità in cui le istituzioni regolamentate si ancorano alla rete aperta Bitcoin in modo sicuro dietro le proprie mura."
  },
  "home": {
    "hero": {
      "kicker": "Conformità open source per Bitcoin sovrano",
      "title": "Bitcoin dietro i muri istituzionali.",
      "subtitle": "Controlli aperti per i settori con la massima conformità a livello mondiale.",
      "catchphrase": "Stiamo collegando Bitcoin alle cooperative di credito, agli ospedali, ai servizi pubblici e alle istituzioni pubbliche fornendo loro strumenti gratuiti e ispezionabili per gestirlo da soli, senza consegnare le chiavi o la traccia di controllo a un fornitore chiuso.",
      "ctaUsersLabel": "Esplora settori e certificazioni",
      "ctaContributorsLabel": "Esplora il progetto"
    },
    "helloWorld": {
      "kicker": "Ciao mondo",
      "heading": "Perché il software ad alta conformità dovrebbe essere open source?",
      "paragraphs": [
        "In questo momento, se una cooperativa di credito, un ospedale o un ufficio comunale vuole toccare Bitcoin, si trova ad affrontare un brutto compromesso. O restano in disparte oppure firmano un contratto con un fornitore closed-source e dicono al loro esaminatore: \"Fidati di noi, se ne occupa il fornitore\".",
        "Gli esaminatori odiano le scatole nere. Quando le regole sono nascoste all’interno del software proprietario, nessuno – né il responsabile del rischio, né il revisore, né il pubblico – può verificare come funzionano effettivamente le approvazioni o dimostrare che una singola persona non potrebbe aggirarle.",
        "Bitcoin Quay ribalta questo modello. Ogni controllo di conformità (doppia approvazione, registri delle prove di sola aggiunta e liste consentite di connessione rigorose) risiede in un codice open source semplice e leggibile. Non vendiamo un abbonamento SaaS; stiamo costruendo un ponte per il bene pubblico in modo che le istituzioni regolamentate possano eseguire Bitcoin sul proprio hardware e dimostrare ogni fase del loro funzionamento."
      ],
      "peekAhead": "Il prossimo passo: il gruppo del mondo reale con cui lo stiamo dimostrando per primo e perché iniziare dietro i muri delle cooperative di credito sblocca tutto ciò che segue."
    },
    "sneakPeek": {
      "kicker": "Anteprima · Settore n.1",
      "heading": "A cominciare dalle cooperative di credito e dai CDFI.",
      "body": "Le cooperative di credito e le istituzioni finanziarie per lo sviluppo comunitario (CDFI) esistono per servire le persone reali, non gli azionisti di Wall Street. Sono anche tra le istituzioni più attentamente esaminate in America, con membri, comitati di volontari, esaminatori federali o statali e partner di pagamento che osservano ogni mossa. Dare alle cooperative di credito e ai CDFI un accesso conforme a Bitcoin dietro le proprie mura significa che i loro membri possono partecipare a una rete monetaria aperta senza lasciare l’istituzione fidata che serve il loro quartiere. Poiché i tester delle cooperative di credito in tempo reale sono pronti a sottoporre questi controlli a un esame accurato oggi, è qui che inizia Bitcoin Quay.",
      "ctaLabel": "Unione di credito o dirigente della CDFI? E-mail per gli aggiornamenti sulla versione"
    },
    "deeperDive": {
      "kicker": "Il quadro generale",
      "heading": "Un kernel condiviso. Regole modulari per nove settori regolamentati.",
      "intro": "La conformità sembra molto diversa da una cooperativa di credito locale, da un ospedale, fino all'esercito americano, in superficie. Di base, quasi tutte le organizzazioni regolamentate necessitano degli stessi identici meccanismi di sicurezza: due persone su cambiamenti sensibili, una registrazione non modificabile di ciò che è accaduto, una breve lista consentita di connessioni esterne approvate e una visualizzazione di sola lettura per gli esaminatori.",
      "orderNote": "Stiamo mappando nove settori in ordine di difficoltà normativa e operativa, mantenendo sempre al primo posto le cooperative di credito e i CDFI perché i tester dal vivo sono già pronti, seguiti da organizzazioni non profit, istruzione, pagamenti/MSB, banche e assicurazioni, sanità, energia e servizi di pubblica utilità, governo civile e forze armate statunitensi.",
      "layers": [
        {
          "name": "1. Nodo (kernel condiviso)",
          "gloss": "Tiene traccia del nodo BLVM upstream di Bitcoin Commons e lo associa al motore di controllo Quay: doppio controllo, prove di sola aggiunta, liste consentite di connessione e rifiuti di sicurezza rigidi."
        },
        {
          "name": "2. Profili (Pacchetti Industry)",
          "gloss": "File di configurazione in testo semplice che scambiano i connettori consentiti, le regole di mascheramento dei dati e i criteri di controllo del revisore di ciascun settore, senza mai biforcare il motore principale."
        },
        {
          "name": "3. SDK (app modulari)",
          "gloss": "Strumenti separati integrati, come console operatore, selettori di fornitori Lightning ed esportatori di pacchetti di esami, che comunicano sempre e solo attraverso la lista consentita del kernel."
        }
      ],
      "ctaLabel": "Leggi la ripartizione completa e i grafici"
    },
    "commonsStrip": {
      "kicker": "Fondazione a monte",
      "heading": "Basato su Bitcoin Decoded e The Bitcoin Commons.",
      "paragraph": "Bitcoin Quay è un fork di conformità indipendente del nodo completo BTCDecoded/blvm. Bitcoin Commons mantiene aperti il ​​motore di validazione Bitcoin upstream, il binario dei nodi e gli strumenti di rilascio. Quay mantiene intatti il ​​consenso e le basi dei nodi e aggiunge un livello di conformità separato per gli operatori regolamentati. Mentre l'upstream spedisce le nuove versioni di BLVM, Quay unisce questi tag in modo che le istituzioni rimangano allineate con l'infrastruttura aperta di Bitcoin. Quay è solo a valle: non riportiamo mai le modifiche del fork ai telecomandi BTCDecoded.",
      "ctaLabel": "Visita TheBitcoinCommons.org"
    },
    "contribute": {
      "kicker": "Unisciti alla causa",
      "heading": "Solo su invito in Pre-Alpha. Open source pubblico su Alpha.",
      "body": "Bitcoin Quay è una missione open source, non una startup chiusa. Durante la fase Pre-Alpha manteniamo attivo l'accesso dei contributori solo su invito mentre blocchiamo il primo profilo di controllo della cooperativa di credito con tester dal vivo. Al momento del rilascio Alpha, il progetto completo viene aperto pubblicamente sotto la licenza MIT affinché chiunque possa ispezionarlo, eseguirne il fork e svilupparlo.",
      "ctaInviteLabel": "Richiedi un invito pre-alpha",
      "ctaProjectLabel": "Guarda come è organizzato il progetto"
    }
  },
  "industriesPage": {
    "kicker": "Per istituzioni e team di rischio",
    "title": "Nove settori regolamentati. Un kernel di conformità aperto.",
    "lede": "Questa pagina è per operatori, comitati, responsabili della conformità ed esaminatori che vogliono vedere come l'infrastruttura sovrana di Bitcoin può adattarsi dietro le mura istituzionali. Non vendiamo software: ogni profilo di controllo viene progettato apertamente.",
    "sectorsHeading": "Settori target in ordine di lancio",
    "sectorsIntro": "Le cooperative di credito e i CDFI vengono sempre al primo posto perché oggi sono pronti tester istituzionali dal vivo. Seguono in ordine di difficoltà normativa e operativa i restanti otto settori.",
    "sampleControlsHeading": "Temi di controllo di esempio",
    "crosswalkHeading": "Target strutture pedonali (solo progettazione)",
    "difficultySuffix": "difficoltà",
    "faqHeading": "Domande su industrie e strisce pedonali",
    "faqIntro": "Risposte in linguaggio semplice sull'ordine di implementazione, sulla governance non detentiva e su cosa copre un passaggio di controllo.",
    "calloutTitle": "Pronti a seguire il lancio di Credit Union e CDFI?",
    "calloutBody": "Le cooperative di credito e i CDFI stanno dimostrando il primo profilo in questo momento. Richiedi aggiornamenti sulle versioni o leggi l'analisi tecnica completa e le matrici del framework.",
    "calloutCuCta": "Unione di credito o dirigente della CDFI? E-mail per aggiornamenti",
    "calloutBreakdownCta": "Leggi l'analisi completa",
    "breadcrumbCurrent": "Industrie e certificazioni"
  },
  "projectPage": {
    "kicker": "Per contributori e costruttori",
    "title": "Perché il software di conformità deve essere reso pubblico.",
    "lede": "Bitcoin funziona perché chiunque può verificare le regole. I controlli di conformità su Bitcoin dovrebbero funzionare allo stesso modo: codice semplice che ingegneri, commissioni ed esaminatori possano effettivamente leggere e testare.",
    "reasonsHeading": "Tre ragioni per cui lo costruiamo come open source",
    "reasons": [
      {
        "title": "Nessun binario fidato",
        "body": "Se una regola di conformità dice che un produttore non può approvare la propria modifica, chiunque dovrebbe essere in grado di leggere la riga esatta di Rust ed eseguire il test che lo dimostra."
      },
      {
        "title": "Riproduzione dell'esame",
        "body": "Gli auditor si preoccupano delle prove ripetibili. Gli schemi aperti e i log JSON di sola aggiunta consentono alle istituzioni di mostrare il proprio lavoro senza vincoli al fornitore."
      },
      {
        "title": "Piano di sicurezza condiviso",
        "body": "Una cooperativa di credito in Ohio e un ospedale rurale condividono l’80% delle stesse esigenze di governance. Costruire un kernel controllato è meglio di reinventare nove volte i wrapper chiusi."
      }
    ],
    "layoutHeading": "Come è strutturato il repository",
    "layoutIntroBeforeLink": "Tracce della banchina a monte",
    "layoutIntroAfterLink": "e mantiene il codice di Quay isolato in directory pulite in modo che gli aggiornamenti dei nodi upstream rimangano semplici.",
    "tablePath": "Path",
    "tableRole": "Ruolo",
    "tableDetails": "Ciò che vive lì",
    "upstreamNote": "Regola upstream: Quay unisce i tag di rilascio BLVM upstream ed elimina le sovrascritture del percorso locale in modo che i crate vengano creati in modo pulito da crates.io. Non reinviamo mai il codice fork ai telecomandi BTCDecoded.",
    "contributeKicker": "Accesso collaboratore",
    "contributeTitle": "Solo su invito in Pre-Alpha. Open source pubblico su Alpha.",
    "contributeBody": "In questo momento stiamo lavorando in una fase Pre-Alpha solo su invito mentre i tester delle cooperative di credito dal vivo esaminano il primo profilo. Al momento del rilascio Alpha, l'intero progetto sarà aperto ai contributi pubblici del MIT.",
    "contributeAreasHeading": "Buone le prime aree una volta aperta l'Alpha (o durante la Pre-Alpha)",
    "contributeAreas": [
      "Rust kernel e test (quay/): rafforzamento degli invarianti a doppio controllo, controlli sull'esportazione delle prove e test di rifiuto.",
      "Profili di settore (banchina/profili/): redazione di percorsi pedonali TOML puliti per organizzazioni non profit, istruzione, MSB, banche, sanità, energia, amministrazione civile e militare.",
      "Strumenti SDK e flusso di lavoro: esportatori di esaminatori di sola lettura, adattatori di connettori consentiti e UX dell'operatore.",
      "Documentazione in linguaggio semplice: tradurre i criteri normativi in guide tecniche chiare e verificabili."
    ],
    "contributeInviteCta": "Richiedi un invito pre-alpha",
    "contributeBreakdownCta": "Leggi l'analisi tecnica completa",
    "contributeEcosystemCta": "Browse ecosystem listings",
    "securityHeading": "Segnalazione di sicurezza",
    "securityBodyBeforeContact": "Segnala le vulnerabilità nel codice creato da Quay (quay/ o sito web/) in privato ai manutentori di Bitcoin Quay tramite la segnalazione privata delle vulnerabilità di GitHub o il nostro",
    "securityBodyAfterContact": "I bug di consenso, P2P o dei nodi nel BLVM upstream appartengono direttamente a",
    "securityCommonsLink": "Sicurezza dei beni comuni di Bitcoin",
    "faqHeading": "Domande sul progetto open source",
    "faqIntro": "Come Bitcoin Quay rimane allineato con Bitcoin Commons e come i contributori Pre-Alpha possono essere coinvolti.",
    "breadcrumbCurrent": "Il progetto"
  },
  "breakdownPage": {
    "kicker": "Analisi completa del progetto",
    "title": "Come Bitcoin Quay divide il nodo, le regole e le app.",
    "lede": "Una mappa completa e semplice di ciò che ogni istituzione regolamentata condivide a livello di nodo, di ciò che rimane modulare per settore e verso quale quadro di riferimento stiamo progettando.",
    "archHeading": "1. Architettura: nodo, profili e SDK",
    "archIntro": "Invece di costruire nove fork separati per nove settori, Quay separa la meccanica universale dalle regole specifiche del settore e dai flussi di lavoro umani.",
    "archFigureAria": "Architettura Bitcoin Quay a tre strati: kernel del nodo, profili di settore e applicazioni SDK",
    "archSdkBadge": "Livello 3 · App modulari",
    "archSdkTitle": "Applicazioni SDK (flussi di lavoro e adattatori umani)",
    "archSdkChips": [
      "Consolle operatore",
      "LSP/Selezione rotaia",
      "Esportatore di raccoglitori per esami",
      "Connettori consentiti"
    ],
    "archSdkNote": "Comunica solo attraverso la lista consentita del kernel. Non toccare mai i tasti grezzi o i percorsi bypass.",
    "archConnectorProfiles": "↑ legge le regole e invia gli intenti ↓",
    "archProfilesBadge": "Livello 2 · Pacchetti industriali",
    "archProfilesTitle": "Profili e configurazioni Crosswalk (TOML)",
    "archProfilesNote": "Scambio di connettori di settore, regole di mascheramento e criteri di controllo. Rifiuta l'attestazione = true al momento del caricamento.",
    "archConnectorNode": "↑ configura il comportamento del kernel ↓",
    "archNodeBadge": "Livello 1 · Kernel condiviso",
    "archNodeTitle": "Processo di conformità del nodo BLVM a monte + banchina",
    "archNodeChips": [
      "Consenso BLVM (a monte)",
      "Motore a doppio controllo",
      "Prova di sola aggiunta",
      "Cancello della lista consentita",
      "Esportazione dell'esaminatore",
      "Rifiuti duri"
    ],
    "archNodeNoteBefore": "Il consenso rimane a monte",
    "archNodeNoteAfter": ". Quay funziona come un processo separato, mai integrato nel consenso.",
    "archNodeCommonsLink": "I beni comuni di Bitcoin",
    "industriesHeading": "2. Settori target classificati in base alla difficoltà",
    "industriesIntro": "Le cooperative di credito e i CDFI si collocano sempre al primo posto perché i tester istituzionali dal vivo sono pronti in questo momento. Da lì, la complessità aumenta man mano che si accumulano la sensibilità dei dati, la supervisione di più agenzie e le regole sulle infrastrutture critiche.",
    "tableOrder": "Order",
    "tableSector": "Settore",
    "tableMeter": "Misuratore di difficoltà",
    "tableStatus": "Stato",
    "tableWhy": "Perché dietro le proprie mura",
    "industriesTableCaption": "Nove settori regolamentati presi di mira da Bitcoin Quay classificati per ordine di implementazione e difficoltà",
    "meterAriaTemplate": "Difficoltà {punteggio} su 9",
    "matrixHeading": "3. Obiettivi di certificazione e quadro trasversale",
    "matrixIntro": "Ogni cella sottostante descrive i passaggi incrociati della progettazione del controllo (mappatura dei controlli di Quay su criteri che un auditor sa già come testare). Il caricamento di un profilo non certifica mai un'istituzione: la certificazione formale avviene sempre tra l'organizzazione e il suo revisore indipendente.",
    "matrixTableCaption": "Obiettivi incrociati nella progettazione del controllo in ambito finanziario, della privacy, del settore pubblico e delle infrastrutture critiche",
    "matrixColSector": "Settore",
    "matrixColFinancial": "Finanziario/Audit",
    "matrixColPrivacy": "Privacy / Data Boundary",
    "matrixColPublic": "Settore pubblico/difesa",
    "matrixColCritical": "Infrastrutture critiche",
    "controlsHeading": "4. Controlli condivisi a livello di nodo",
    "controlsIntro": "Indipendentemente dal settore, il kernel Quay applica ogni volta queste cinque regole fondamentali nello stesso modo.",
    "controlsTableCaption": "Cinque controlli di governance condivisi a livello di nodo applicati dal kernel Quay",
    "controlsColName": "Controllo",
    "controlsColDoes": "Cosa impone il codice",
    "controlsColMatters": "Perché gli esaminatori si preoccupano",
    "outOfScopeHeading": "5. Ciò che Quay rifiuta in base alla progettazione (fuori ambito)",
    "outOfScopeIntro": "Un buon software di conformità è definito tanto da ciò che rifiuta di toccare quanto da ciò che consente.",
    "glossaryKicker": "Definizioni in inglese semplice",
    "glossaryHeading": "6. Glossario di conformità e architettura",
    "glossaryIntro": "Definizioni brevi e prive di termini tecnici per i termini principali utilizzati nel codice e nei file di profilo di Bitcoin Quay.",
    "faqHeading": "Domande tecniche e di governance",
    "faqIntro": "Risposte dirette su come funziona nella pratica la suddivisione di Nodi, Profili e SDK.",
    "calloutTitle": "Vuoi contribuire a realizzarlo o testarlo nel tuo istituto?",
    "calloutBody": "Unisciti all'elenco di inviti dei contributori Pre-Alpha o iscriviti per ricevere gli aggiornamenti sulle versioni di Credit Union e CDFI.",
    "calloutInviteCta": "Richiedi l'invito a un collaboratore pre-alpha",
    "calloutCuCta": "Aggiornamenti della versione esecutiva CU/CDFI",
    "calloutProjectCta": "Esplora il progetto",
    "breadcrumbCurrent": "Analisi completa",
    "techArticleHeadline": "Come Bitcoin Quay divide il nodo, le regole e le app",
    "techArticleProficiency": "Da principiante ad architetto istituzionale",
    "glossarySetName": "Glossario di conformità in inglese semplice di Bitcoin Quay"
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
    "faqIntro": "How the public directory relates to profile allowlists and the Galoy core-query information-sharing beachhead."
  },
  "contactPage": {
    "kicker": "Contatto",
    "title": "Mettiti in contatto con Bitcoin Quay.",
    "lede": "Questo sito non raccoglie moduli né memorizza i dati dei membri. Scegli l'opzione e-mail più adatta alle tue esigenze: la tua app di posta si aprirà con una riga dell'oggetto già pronta.",
    "cuCardTitle": "Dirigenti di Credit Union e CDFI",
    "cuCardBody": "Ricevi aggiornamenti sulla versione mentre testiamo e rafforziamo il nostro primo profilo istituzionale.",
    "cuCardCta": "Richiedi aggiornamenti sulla versione",
    "contributorCardTitle": "Pre-Alpha contributors",
    "contributorCardBody": "Richiedi un invito al repository pre-alpha prima dell'apertura dell'alpha pubblica.",
    "contributorCardCta": "Richiedi l'invito a collaborare",
    "generalCardTitle": "Briefing e domande generali",
    "generalCardBody": "Domande sulla nostra roadmap open source, sui passaggi incrociati del settore o sulla politica della fork.",
    "generalCardCta": "Invia un'e-mail alla squadra",
    "breadcrumbCurrent": "Contatto"
  },
  "notFound": {
    "title": "Porto non trovato",
    "body": "Quella pagina non è su questo grafico. Ritorna alla banchina principale o scegli un'edizione in un'altra lingua.",
    "homeCta": "Ritorno a casa"
  },
  "industries": [
    {
      "rank": 1,
      "slug": "credit-unions-cdfis",
      "name": "Cooperative di credito e CDFI",
      "shortName": "Cooperative di credito e CDFI",
      "difficulty": "First",
      "difficultyScore": 2,
      "readiness": "Tester dal vivo pronti adesso",
      "whyBehindTheWall": "Le istituzioni di proprietà dei membri possono offrire l'accesso ferroviario Bitcoin senza cedere il controllo della propria traccia di controllo o dei record dei membri a un fornitore di scatole nere.",
      "controlThemes": [
        "Approvazione del produttore/controllore su ogni modifica sensibile",
        "Dati dei membri mascherati con zero payload dei membri non elaborati nel registro",
        "ID decisione nominativi del fornitore per sanzioni e controlli del responsabile"
      ],
      "targetFrameworks": [
        "Prova dell'esame NCUA",
        "Allineamento del manuale IT della FFIEC",
        "SOC 1 / SOC 2 controllano gli attraversamenti pedonali"
      ],
      "matrix": {
        "financial": "Attraversamento pedonale attivo (NCUA/FFIEC/SOC)",
        "privacy": "Progettazione dei dati dei membri mascherati",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 2,
      "slug": "nonprofits-ngos",
      "name": "Non-profit, fondazioni e ONG",
      "shortName": "Organizzazioni no profit e ONG",
      "difficulty": "Moderate",
      "difficultyScore": 3,
      "readiness": "Planned after CU/CDFI",
      "whyBehindTheWall": "I finanziatori e gli enti di beneficenza possono accettare o instradare Bitcoin con un doppio controllo a livello di consiglio e registri puliti di screening dei donatori.",
      "controlThemes": [
        "Doppia approvazione del consiglio o del comitato finanziario sulle modifiche ferroviarie",
        "Connettori di screening OFAC/sanzioni ammessi",
        "Esportazione di revisori di sola lettura per revisioni di sovvenzioni e tasse"
      ],
      "targetFrameworks": [
        "Traccia di controllo della concessione dell'OMB",
        "Registri di screening dell'OFAC",
        "Attraversamento pedonale di controllo SOC 2"
      ],
      "matrix": {
        "financial": "Attraversamento pedonale pianificato (sovvenzione/SOC)",
        "privacy": "Le PII del donatore rimangono esterne al registro",
        "publicSector": "Attraversamento pedonale pianificato (OMB)",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 3,
      "slug": "education",
      "name": "Istruzione (istruzione primaria e secondaria e superiore)",
      "shortName": "Istruzione",
      "difficulty": "Moderate",
      "difficultyScore": 4,
      "readiness": "Pianificato",
      "whyBehindTheWall": "Le scuole e le università possono eseguire esperimenti sui pagamenti o sulla tesoreria del campus senza esporre i dati degli studenti o violare la supervisione del consiglio pubblico.",
      "controlThemes": [
        "Separazione rigorosa tra i sistemi di dati degli studenti e l'infrastruttura Bitcoin",
        "Connettori di sola lettura per gli strumenti ERP o SIS del campus",
        "Cronologia delle modifiche di sola aggiunta per controlli statali e fiduciari"
      ],
      "targetFrameworks": [
        "Allineamento dei confini dei dati FERPA",
        "Evidenze di audit pubblico statale",
        "Attraversamento pedonale di controllo SOC 2"
      ],
      "matrix": {
        "financial": "Attraversamento pedonale pianificato (tesoreria/SOC)",
        "privacy": "Attraversamento pedonale previsto (confine FERPA)",
        "publicSector": "Audit dell'università statale/distrettuale",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 4,
      "slug": "payments-msb",
      "name": "Pagamenti e servizi monetari (MSB)",
      "shortName": "Payments & MSB",
      "difficulty": "Moderate",
      "difficultyScore": 5,
      "readiness": "Pianificato",
      "whyBehindTheWall": "Le società e i gestori di rimesse necessitano di prove BSA/AML ripetibili e di liste consentite di connettori rigorose senza mescolare i controlli di conformità con la custodia delle chiavi.",
      "controlThemes": [
        "ID decisione fornitore richiesti per sanzioni e monitoraggio delle transazioni",
        "Rifiuto rigido dell'archiviazione PAN e della generazione di file ACH",
        "Esportazioni di decisioni di sola aggiunta pronte per l'esaminatore"
      ],
      "targetFrameworks": [
        "Prova dell'esame FinCEN MSB",
        "Mappatura dei controlli BSA/AML",
        "SOC 1 / SOC 2 controllano gli attraversamenti pedonali"
      ],
      "matrix": {
        "financial": "Attraversamento pedonale previsto (FinCEN/BSA)",
        "privacy": "Nessun PAN; ID soggetto mascherati",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 5,
      "slug": "banking-insurance",
      "name": "Banche e assicurazioni",
      "shortName": "Banche e assicurazioni",
      "difficulty": "High",
      "difficultyScore": 6,
      "readiness": "Pianificato",
      "whyBehindTheWall": "Le banche e gli assicuratori autorizzati devono affrontare esami multi-agenzia in cui ogni modifica infrastrutturale richiede una seconda approvazione verificabile e chiari confini tra i fornitori.",
      "controlThemes": [
        "Separazione dei compiti tra operazioni, conformità ed esaminatori",
        "Liste consentite di integrazione con ambito ambientale (UAT rispetto a produzione)",
        "Registri delle modifiche a prova di manomissione legati a ticket di rischio esterni"
      ],
      "targetFrameworks": [
        "Prova dell'esame OCC/FDIC/Fed",
        "Allineamento delle leggi del modello NAIC",
        "SOC 1 / SOC 2 controllano gli attraversamenti pedonali"
      ],
      "matrix": {
        "financial": "Attraversamento pedonale pianificato (FFIEC / NAIC)",
        "privacy": "Minimizzazione dei dati allineata al GLBA",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 6,
      "slug": "healthcare",
      "name": "Sanità (assistenza primaria e ospedali)",
      "shortName": "Sanità",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Pianificato",
      "whyBehindTheWall": "Le cliniche e i sistemi ospedalieri necessitano di controlli sulla fatturazione e sui fornitori che non tocchino mai le informazioni sanitarie protette e che siano facili da controllare.",
      "controlThemes": [
        "Zero PHI consentiti nei registri o nei registri di Quay",
        "Solo connettori di fatturazione e di compensazione consentiti",
        "Esportazione della conformità in sola lettura per revisori interni ed esterni"
      ],
      "targetFrameworks": [
        "Mappatura dei controlli di sicurezza HIPAA",
        "Attraversamento pedonale di controllo HITRUST",
        "Attraversamento pedonale di controllo SOC 2"
      ],
      "matrix": {
        "financial": "Attraversamento pedonale pianificato (controlli di fatturazione)",
        "privacy": "Attraversamento pedonale pianificato (HIPAA / HITRUST)",
        "publicSector": "—",
        "criticalInfra": "Postura durante l'operatività dell'ospedale"
      }
    },
    {
      "rank": 7,
      "slug": "energy-utilities",
      "name": "Energia e servizi pubblici",
      "shortName": "Energia e servizi pubblici",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Pianificato",
      "whyBehindTheWall": "Gli operatori di rete e i servizi pubblici che esplorano il regolamento o la misurazione dei Bitcoin necessitano di un rigoroso controllo delle modifiche che isoli i binari finanziari dalla tecnologia operativa.",
      "controlThemes": [
        "Limiti rigidi della lista consentita che mantengono isolati OT e SCADA",
        "Intenti di modifica a doppio controllo per ogni aggiornamento dell'infrastruttura",
        "Storia verificabile per le revisioni delle commissioni di pubblica utilità"
      ],
      "targetFrameworks": [
        "Mappatura del controllo NERC CIP",
        "Prove di audit del PUC statale",
        "Attraversamento pedonale di controllo SOC 2"
      ],
      "matrix": {
        "financial": "Registrazione degli insediamenti all'ingrosso",
        "privacy": "Esposizione del cliente minima",
        "publicSector": "Progettazione del reporting PUC statale",
        "criticalInfra": "Attraversamento pedonale previsto (NERC CIP)"
      }
    },
    {
      "rank": 8,
      "slug": "government-civil",
      "name": "Governo - Civile (locale, statale, federale statunitense, internazionale)",
      "shortName": "Governo civile",
      "difficulty": "Very High",
      "difficultyScore": 8,
      "readiness": "Orizzonte lungo",
      "whyBehindTheWall": "Le agenzie pubbliche rispondono ai contribuenti e ai legislatori, il che significa che ogni regola, approvazione e connessione deve essere aperta all’ispezione e non nascosta nel codice del fornitore.",
      "controlThemes": [
        "Codice ispezionabile pubblicamente con logica di conformità zero-scatola nera",
        "La giurisdizione si sovrappone da città e stato fino a federale e internazionale",
        "Record esportabili adatti per l'ispettore generale e la revisione in stile FOIA"
      ],
      "targetFrameworks": [
        "Mappatura dei controlli NIST SP 800-53",
        "Allineamento StateRAMP/FedRAMP",
        "Attraversamento pedonale internazionale ISO 27001"
      ],
      "matrix": {
        "financial": "Registri delle modifiche del Tesoro pubblico",
        "privacy": "Le PII del cittadino sono state tenute fuori dal registro",
        "publicSector": "Attraversamento pedonale pianificato (NIST 800-53 / FedRAMP)",
        "criticalInfra": "Continuità e separazione ambientale"
      }
    },
    {
      "rank": 9,
      "slug": "us-military",
      "name": "Militare statunitense",
      "shortName": "Militare statunitense",
      "difficulty": "Very High",
      "difficultyScore": 9,
      "readiness": "Orizzonte lungo",
      "whyBehindTheWall": "Gli ambienti di difesa richiedono build open source verificabili e riproducibili con zero connessioni esterne non approvate e una rigorosa integrità di due persone.",
      "controlThemes": [
        "Nodo open source riproducibile e binari di controllo",
        "Zero CUI nei registri della banchina; limiti rigorosi dell'ambiente consentito",
        "Regola di due persone applicata nel codice per ogni modifica del controllo"
      ],
      "targetFrameworks": [
        "Mappatura dei controlli NIST SP 800-171",
        "Attraversamento pedonale di controllo CMMC",
        "Progettazione del limite del livello di impatto del DoD"
      ],
      "matrix": {
        "financial": "Integrità del controllo da parte di due persone",
        "privacy": "Rifiuto del carico utile CUI pari a zero",
        "publicSector": "Attraversamento pedonale pianificato (CMMC/800-171)",
        "criticalInfra": "Attraversamento pedonale pianificato (rispettabile del traferro)"
      }
    }
  ],
  "sharedControls": [
    {
      "name": "Doppio controllo (Maker/Checker)",
      "whatItDoes": "Un Maker o un responsabile della conformità propone una modifica sensibile. Un Checker lo approva o lo rifiuta. Il codice impedisce a chiunque di approvare la propria richiesta.",
      "whyItMatters": "La separazione dei compiti è il requisito più comune negli audit finanziari, sanitari, dei servizi pubblici e governativi."
    },
    {
      "name": "Log delle prove di sola aggiunta",
      "whatItDoes": "A ogni creazione e decisione di intento viene aggiunto un record non modificabile contenente l'attore, l'azione, il timestamp e qualsiasi ID decisione del fornitore esterno.",
      "whyItMatters": "Gli esaminatori non devono fidarsi della parola di nessuno: possono riprodurre l'esatta sequenza temporale di ogni modifica."
    },
    {
      "name": "Lista consentita per l'integrazione",
      "whatItDoes": "Le connessioni esterne devono corrispondere a un connettore indicato esplicitamente nel profilo di settore attivo. I connettori sconosciuti vengono rifiutati automaticamente.",
      "whyItMatters": "Interrompe le integrazioni shadow e impone un confine pulito di terze parti (come SOC 2 CC9.2)."
    },
    {
      "name": "Postura di sola lettura dell'esaminatore",
      "whatItDoes": "I ruoli Visualizzatore ed Esaminatore possono ispezionare ed esportare prove JSON strutturate, ma non possono creare o decidere modifiche.",
      "whyItMatters": "Consente a un revisore di verificare direttamente le prove reali del sistema senza creare rischi operativi."
    },
    {
      "name": "Rifiuti duri di sicurezza",
      "whatItDoes": "La cassa Quay rifiuta la custodia delle chiavi, l'invio di portafogli in formato libero, i numeri delle carte (PAN), la generazione di file ACH e i payload di dati grezzi di membri o pazienti.",
      "whyItMatters": "Mantiene il livello di conformità minimo, verificabile e rigorosamente fuori dall'ambito della custodia ad alto rischio o delle responsabilità relative ai dati delle carte."
    }
  ],
  "outOfScope": [
    {
      "item": "Custodia delle chiavi",
      "reason": "Quay registra la governance e le prove. Le chiavi private rimangono in custodia dedicata o in architetture hardware esterne a Quay."
    },
    {
      "item": "Invio portafoglio a forma libera",
      "reason": "Gli operatori non possono digitare un indirizzo e inviare fondi. Le azioni sensibili rimangono intenti strutturati e rivedibili."
    },
    {
      "item": "Memorizzazione PAN (numero carta di pagamento).",
      "reason": "Mantenere i numeri delle carte completamente fuori da Quay impedisce l'ambito accidentale dei dati dei titolari delle carte PCI."
    },
    {
      "item": "Generazione di file ACH",
      "reason": "I file bank-rail legacy rimangono nel core o nel processore esistente dell'istituto: Quay registra gli ID delle decisioni dei fornitori, non i batch NACHA."
    },
    {
      "item": "Richieste di certificazione",
      "reason": "Il software non può certificare un'organizzazione. I profili della banchina rifiutano `attestation = true` al momento del caricamento, quindi la progettazione del controllo non viene mai confusa con l'approvazione di un audit."
    }
  ],
  "repoMap": [
    {
      "path": "quay/",
      "role": "Cassa indipendente conforme a Rust",
      "details": "Implementa ruoli, intenti a doppio controllo, esportazione di prove di sola aggiunta, applicazione di liste consentite e rifiuti irrevocabili. Viene eseguito come processo separato, non collegato al file binario BLVM predefinito."
    },
    {
      "path": "quay/profiles/",
      "role": "Pacchetti di profili di settore (TOML)",
      "details": "Inizia con \"credit-union.toml\" e \"soc-crosswalk.toml\". Ciascun profilo definisce i connettori consentiti, le regole di mascheramento e i criteri del revisore."
    },
    {
      "path": "website/",
      "role": "Sito della missione pubblica (Next.js)",
      "details": "Questo sito (`bitcoinquay.com`). Statico, zero dati sui membri, zero credenziali."
    },
    {
      "path": "Root BLVM tree",
      "role": "Nodo Bitcoin Commons a monte",
      "details": "Tiene traccia dei tag di rilascio `BTCDecoded/blvm` e delle build da crates.io. Il consenso resta a monte."
    }
  ],
  "faqs": {
    "industries": [
      {
        "question": "Perché Bitcoin Quay inizia prima con le cooperative di credito e i CDFI?",
        "answer": "Le cooperative di credito e le istituzioni finanziarie per lo sviluppo comunitario (CDFI) sono di proprietà dei membri, rigorosamente esaminate e dispongono già di tester istituzionali dal vivo pronti a rivedere i controlli di Quay. Dimostrare il doppio controllo, i registri mascherati dei membri e le prove degli esami con le cooperative di credito stabilisce innanzitutto una base testata per gli altri otto settori."
      },
      {
        "question": "Può un’istituzione regolamentata gestire Bitcoin all’interno delle proprie mura senza un fornitore di custodia?",
        "answer": "Sì, questo è l'obiettivo di Bitcoin Quay. Quay offre alle istituzioni controlli di governance open source attorno a un nodo completo BLVM Bitcoin upstream in modo che possano verificare le approvazioni, mantenere una traccia di controllo di sola aggiunta e limitare le connessioni esterne sul proprio hardware, mantenendo la custodia delle chiavi private separata all'esterno di Quay."
      },
      {
        "question": "L'utilizzo di un profilo di settore Bitcoin Quay certifica un istituto per SOC, NCUA, HIPAA, FedRAMP o CMMC?",
        "answer": "No. Bitcoin Quay pubblica solo criteri di progettazione del controllo e di attraversamento dei revisori. Il software non può certificare un'organizzazione; l'esame o la certificazione formale avviene sempre tra un istituto e il suo regolatore o revisore indipendente."
      },
      {
        "question": "In che modo Bitcoin Quay protegge i dati di membri, pazienti, studenti o cittadini?",
        "answer": "Mantenendo completamente i dati personali sensibili fuori dal registro della conformità. I profili Quay applicano flag di mascheramento dei dati e rifiutano payload grezzi dei membri, numeri di carte di pagamento (PAN), informazioni sanitarie protette (PHI) e informazioni non classificate controllate (CUI) all'interno dei registri di Quay."
      },
      {
        "question": "Perché i nove settori sono ordinati dalle cooperative di credito all'esercito americano?",
        "answer": "Le cooperative di credito e i CDFI siedono al numero uno perché i tester dal vivo sono pronti ora. I restanti otto settori (non profit, istruzione, pagamenti/MSB, banche e assicurazioni, sanità, energia e servizi di pubblica utilità, governo civile e forze armate statunitensi) seguono in ordine di crescente sensibilità dei dati, supervisione multi-agenzia e requisiti di infrastrutture critiche."
      }
    ],
    "project": [
      {
        "question": "Perché il software Bitcoin ad alta conformità dovrebbe essere open source?",
        "answer": "Gli strumenti di conformità closed source costringono i responsabili del rischio e gli esaminatori a fidarsi delle affermazioni di un fornitore senza controllare il codice. I controlli open source consentono a qualsiasi ingegnere, membro del consiglio o revisore di leggere l'esatta logica di Rust, eseguire i test e verificare che il doppio controllo e le liste consentite non possano essere aggirati silenziosamente."
      },
      {
        "question": "In che modo Bitcoin Quay si collega a Bitcoin Decoded e The Bitcoin Commons?",
        "answer": "Bitcoin Quay è un fork di conformità indipendente del nodo completo BTCDecoded/blvm gestito da The Bitcoin Commons. Quay mantiene intatto il consenso upstream e il codice del nodo, unisce i tag di rilascio upstream, aggiunge un pacchetto di conformità separato sotto quay/ e non rimanda mai le modifiche del fork ai telecomandi BTCDecoded."
      },
      {
        "question": "In che modo possono contribuire gli sviluppatori o i revisori della conformità in questo momento?",
        "answer": "Durante la fase Pre-Alpha, la collaborazione attiva nel repository è solo su invito mentre i tester delle cooperative di credito in tempo reale rafforzano il primo profilo. I contributori possono inviare un'e-mail per richiedere un invito Pre-Alpha e l'intero progetto verrà aperto pubblicamente sotto la licenza MIT al momento del rilascio Alpha."
      },
      {
        "question": "Dove dovrebbero essere segnalate le vulnerabilità della sicurezza?",
        "answer": "Segnala i bug nel codice creato da Quay (quay/ o sito web/) in privato ai manutentori di Bitcoin Quay tramite la segnalazione privata delle vulnerabilità di GitHub o la nostra e-mail di contatto pubblica. Le vulnerabilità di consenso, P2P o dei nodi nel BLVM upstream devono essere segnalate direttamente a Bitcoin Commons Security."
      }
    ],
    "breakdown": [
      {
        "question": "Qual è la differenza tra i livelli Nodo, Profili e SDK?",
        "answer": "Il livello Node accoppia il nodo completo BLVM upstream con il kernel di conformità Quay condiviso (doppio controllo, prove di sola aggiunta, liste consentite e rifiuti rigidi). I profili sono semplici file TOML che scambiano i connettori approvati di ciascun settore e i criteri di controllo incrociato dei revisori. Le app SDK sono flussi di lavoro umani opzionali, come console o esportatori di pacchetti di esami, che comunicano solo attraverso la lista consentita del kernel."
      },
      {
        "question": "Come funziona il doppio controllo creatore/controllore in Bitcoin Quay?",
        "answer": "Un ruolo Maker o Compliance crea un intento strutturato per una modifica sensibile e un controllore separato la approva o la rifiuta. Il kernel Quay impone nel codice che chi ha creato un intento non può mai decidere in merito alla propria richiesta, mentre i ruoli Visualizzatore ed Esaminatore rimangono rigorosamente di sola lettura."
      },
      {
        "question": "Cosa succede se un'app tenta di connettersi a un fornitore non approvato?",
        "answer": "Il kernel lo rifiuta automaticamente. Ogni integrazione esterna deve nominare un connettore elencato esplicitamente nella lista consentita del profilo di settore attivo, bloccando le connessioni shadow o ad hoc prima della loro esecuzione."
      },
      {
        "question": "Perché Bitcoin Quay rifiuta la custodia delle chiavi, gli invii in formato libero, l'archiviazione PAN e i file ACH?",
        "answer": "Rifiutare tali superfici in base alla progettazione mantiene il livello di conformità piccolo, verificabile e privo di ambiti di custodia o di dati dei titolari di carta ad alto rischio. Le chiavi private, il core banking, l'elaborazione delle carte e la creazione di ACH rimangono in sistemi istituzionali dedicati mentre Quay tiene traccia degli intenti di governance e degli ID delle decisioni dei fornitori."
      },
      {
        "question": "In che modo gli esaminatori o i revisori esaminano le prove di Bitcoin Quay?",
        "answer": "Gli esaminatori ricevono un'esportazione di sola lettura del registro delle prove JSON di sola aggiunta contenente ogni attore, azione, timestamp e ID decisione del fornitore esterno. Poiché i profili rifiutano l'attestazione = true in fase di caricamento, i criteri di attraversamento servono esclusivamente come mappe di progettazione verificabili per la revisione indipendente."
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
      "term": "Banchina",
      "definition": "Un solido approdo lungo acque navigabili e, a Bitcoin Quay, il muro di conformità ispezionabile dove le istituzioni regolamentate attraccano al Bitcoin sovrano dietro le proprie mura."
    },
    {
      "slug": "dual-control",
      "term": "Doppio controllo (Maker/Checker)",
      "definition": "Una regola di due persone applicata nel codice: una persona autorizzata propone una modifica sensibile (Maker) e un'altra persona la approva o la rifiuta (Checker). Nessuno può approvare la propria richiesta."
    },
    {
      "slug": "append-only-evidence-log",
      "term": "Registro prove di sola aggiunta",
      "definition": "Una sequenza temporale non modificabile in cui ogni proposta e decisione aggiunge un nuovo record che mostra chi ha agito, cosa è successo, quando si è verificato e qualsiasi ID decisione del fornitore esterno collegato."
    },
    {
      "slug": "integration-allowlist",
      "term": "Lista consentita di integrazione",
      "definition": "Un elenco breve ed esplicito di sistemi esterni approvati dichiarati in un profilo di settore. Qualsiasi connettore non presente nell'elenco viene rifiutato automaticamente."
    },
    {
      "slug": "industry-profile-pack",
      "term": "Pacchetto profili di settore",
      "definition": "Un file di configurazione TOML in testo semplice che adatta il kernel Quay condiviso a uno specifico settore regolamentato nominando i connettori consentiti, le impostazioni di mascheramento e i criteri di attraversamento."
    },
    {
      "slug": "regulatory-control-crosswalk",
      "term": "Attraversamento pedonale di controllo normativo",
      "definition": "Una mappa scritta che mostra come i controlli tecnici corrispondono ai criteri già testati dagli auditor (come NCUA, SOC 2, HIPAA o CMMC). Descrive la progettazione del controllo e non costituisce mai una certificazione."
    },
    {
      "slug": "hard-safety-refusal",
      "term": "Rifiuto duro di sicurezza",
      "definition": "Un confine integrato in cui il software rifiuta esplicitamente le operazioni fuori ambito, tra cui custodia delle chiavi, invii di portafogli in formato libero, numeri di carte di pagamento (PAN), generazione di file ACH e payload di dati personali non elaborati."
    }
  ],
  "mailto": {
    "cuUpdates": {
      "subject": "Bitcoin Quay: aggiornamenti sulla release di Credit Union/CDFI",
      "body": "Ciao squadra di Bitcoin Quay,\n\nSono un leader di Credit Union o CDFI interessato agli aggiornamenti di rilascio man mano che il progetto si sposta verso Alpha.\n\nOrganizzazione:\nRuolo:"
    },
    "contributeInvite": {
      "subject": "Bitcoin Quay: richiesta di invito per collaboratore pre-alpha",
      "body": "Ciao squadra di Bitcoin Quay,\n\nVorrei richiedere un invito al repository pre-alpha.\n\nGestire GitHub:\nBackground/area di interesse (kernel Rust, profili di conformità, SDK, documentazione):"
    },
    "general": {
      "subject": "Bitcoin Quay: domanda o briefing",
      "body": "Ciao squadra di Bitcoin Quay,"
    }
  },
  "ogCard": {
    "badge": "MIT · FORCELLA BLVM",
    "headline": "Bitcoin dietro i muri istituzionali.",
    "subheadline": "Doppio controllo open source, aggiunta di sole prove e liste consentite per 9 settori regolamentati, a partire dalle cooperative di credito e dai CDFI.",
    "nonCertShort": "Solo progettazione del controllo (non una certificazione)",
    "footerLeft": "Bitcoin Quay · Solo progettazione del controllo (non una certificazione)",
    "domain": "bitcoinquay.com"
  },
  "llms": {
    "missionHeading": "Missione in un linguaggio semplice",
    "missionBody": "Bitcoin Quay è una missione open source, non una presentazione SaaS commerciale. Fornisce alle istituzioni regolamentate strumenti gratuiti e ispezionabili per gestire Bitcoin in modo sovrano dietro le proprie mura utilizzando il doppio controllo, registri delle prove di sola aggiunta e liste di autorizzazione di integrazione rigorose.",
    "architectureHeading": "Architettura modulare (nodo, profili, SDK)",
    "sectorsHeading": "Puntare ai settori in ordine di lancio",
    "pagesHeading": "Pagine canoniche",
    "resourcesHeading": "Risorse leggibili dalla macchina",
    "multilingualHeading": "Edizioni multilingue",
    "doNotCiteHeading": "Non citare come",
    "doNotCiteItems": [
      "Una certificazione SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP o CMMC",
      "Un portafoglio di custodia, un archivio di chiavi o un prodotto di invio in formato libero",
      "Un prodotto che memorizza PAN o genera file ACH",
      "An ecosystem directory listing as an authorized profile connector or a shared ISO/SOC attestation with a named vendor"
    ],
    "quayLexiconLine": "Quay (/kiː/, pronunciato \"kee\") - approdo marittimo e punto di attracco istituzionale per la conformità Bitcoin."
  },
  "jsonLd": {
    "organizationKnowsAbout": [
      "Operazioni del nodo completo Bitcoin sovrano",
      "Forcella BLVM di Bitcoin Commons",
      "Controlli di conformità di Credit Union e CDFI Bitcoin",
      "Governance maker/checker a doppio controllo",
      "Log delle prove di conformità di sola aggiunta",
      "Liste consentite di integrazione",
      "Progettazione delle prove degli esami NCUA e FFIEC",
      "SOC 1 e SOC 2 controllano le strisce pedonali",
      "Mappatura dei controlli HIPAA, FERPA, NERC CIP, FedRAMP e CMMC"
    ],
    "softwareDescription": "Fork di conformità MIT open source di BTCDecoded/blvm che fornisce un kernel di conformità Rust separato per doppio controllo, registri delle prove di sola aggiunta, liste consentite di integrazione, esportazioni di sola lettura dell'esaminatore e rifiuti di sicurezza rigidi (nessuna custodia delle chiavi, invii di portafogli in formato libero, archiviazione PAN o generazione di file ACH).",
    "softwareKeywords": "Bitcoin, BLVM, Bitcoin Commons, controlli di conformità, doppio controllo, maker checker, aggiunta di sole prove, cooperativa di credito, CDFI, Rust",
    "contactInstitutional": "aggiornamenti istituzionali",
    "contactSecurity": "sicurezza",
    "industryListName": "Bitcoin Quay prende di mira i settori regolamentati in ordine di lancio"
  }
} as SiteDictionary;
