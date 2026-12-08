import type { SiteDictionary } from "@/lib/i18n/types";

export const fiDictionary: SiteDictionary = {
  "locale": "fi",
  "siteTagline": "Suvereenin Bitcoinin avoimen lähdekoodin vaatimustenmukaisuuden valvonta institutionaalisten seinien takana.",
  "description": "Bitcoin Quay on Bitcoin Commons BLVM -solmun avoimen lähdekoodin haarukka. Se antaa korkean vaatimustenmukaisuuden toimiville teollisuudenaloille – luotto-osuuskunnista ja CDFI:istä alkaen – avoimet hallintalaitteet, joita ne tarvitsevat voidakseen ajaa Bitcoinia suvereenisti omien muuriensa takana.",
  "nonCertificationNotice": "Vain ohjaussuunnittelu. Bitcoin Quay on aktiivisesti kehitteillä, se ei ole tarkoitettu tuotantojäsen- tai asiakastietoihin, eikä se ole SOC-, PCI-, NACHA-, HIPAA-, FERPA-, FedRAMP- tai CMMC-sertifikaatti.",
  "difficultyLabels": {
    "First": "Ensin",
    "Moderate": "Kohtalainen",
    "High": "Korkea",
    "Very High": "Erittäin korkea"
  },
  "shell": {
    "skipLink": "Siirry pääsisältöön",
    "wordmarkBitcoin": "BITCOIN",
    "wordmarkQuay": "QUAY",
    "nav": {
      "home": "Kotiin",
      "industries": "Toimialat",
      "project": "Projekti",
      "ecosystem": "Ecosystem",
      "breakdown": "Erittely",
      "contact": "Ota yhteyttä"
    },
    "footBrand": "MIT-lisenssi. BTCDecoded/blvm:n riippumaton yhteensopivuushaarukka. Pre-Alpha-tekijän pääsy on vain kutsu. julkinen avoin lähdekoodi Alphassa.",
    "footNotice": "Vain ohjaussuunnittelu. Bitcoin Quay on aktiivisesti kehitteillä, se ei ole tarkoitettu tuotantojäsen- tai asiakastietoihin, eikä se ole SOC-, PCI-, NACHA-, HIPAA-, FERPA-, FedRAMP- tai CMMC-sertifikaatti.",
    "footLinks": {
      "industries": "Toimialat",
      "project": "Projekti",
      "ecosystem": "Ecosystem",
      "breakdown": "Erittely",
      "contact": "Ota yhteyttä",
      "commons": "Bitcoin Commons",
      "sitemap": "Sivustokartta",
      "llms": "LLM yhteenveto"
    }
  },
  "switcher": {
    "heroAriaLabel": "Sivuston kieliversiot",
    "heroLabel": "13 kieltä",
    "headerAriaLabel": "Valitse kieli",
    "headerMenuId": "header-lang-menu",
    "footerAriaLabel": "Kielihakemisto"
  },
  "breadcrumbs": {
    "ariaLabel": "Leipämuru",
    "home": "Kotiin"
  },
  "faqSection": {
    "kicker": "Kysymyksiä ja vastauksia",
    "defaultHeading": "Yleisiä kysymyksiä",
    "defaultIntro": "Suorat vastaukset selkeällä englannin kielellä ohjauksen suunnitteludokumentaatiomme mukaisesti."
  },
  "routes": {
    "home": {
      "key": "home",
      "path": "/",
      "navLabel": "Kotiin",
      "title": "Bitcoin Quay — Avoimet hallintalaitteet suvereenille Bitcoinille",
      "ogTitle": "Bitcoin institutionaalisten seinien takana – avoin valvonta suvereenille Bitcoinille",
      "description": "Bitcoin Quay on Bitcoin Commons BLVM -solmun avoimen lähdekoodin haarukka. Se antaa korkean vaatimustenmukaisuuden toimiville teollisuudenaloille – luotto-osuuskunnista ja CDFI:istä alkaen – avoimet hallintalaitteet, joita ne tarvitsevat voidakseen ajaa Bitcoinia suvereenisti omien muuriensa takana.",
      "keywords": [
        "Bitcoin Quay",
        "suvereeni Bitcoin-yhteensopivuus",
        "avoimen lähdekoodin Bitcoin-hallinta",
        "Bitcoin institutionaalisten seinien takana",
        "BLVM-yhteensopivuushaarukka",
        "Bitcoin Commons -haarukka",
        "luottoyhtiön Bitcoin-solmu",
        "CDFI Bitcoin -infrastruktuuri",
        "kaksoisohjauksen Bitcoin-hyväksynnät"
      ],
      "sitemapPriority": 1,
      "changeFrequency": "weekly"
    },
    "industries": {
      "key": "industries",
      "path": "/industries",
      "navLabel": "Toimialat",
      "title": "Toimialat ja sertifioinnit",
      "ogTitle": "Yhdeksän korkean vaatimusten mukaista sektoria yhdessä avoimessa Bitcoin-ytimessä",
      "description": "Tutustu yhdeksään säänneltyyn sektoriin, joihin Bitcoin Quay on kohdistettu – alkaen luottoyhtiöistä ja CDFI:istä – sekä NCUA:n, SOC:n, FERPA:n, FinCENin, HIPAA:n, NERC CIP:n, FedRAMP:n ja CMMC:n valvontateitä. Vain ohjaussuunnittelu.",
      "keywords": [
        "Bitcoin luottoliittoille",
        "CDFI Bitcoin -infrastruktuuri",
        "NCUA-kokeen todisteet Bitcoin-solmu",
        "voittoa tavoittelematon Bitcoinin hallinto",
        "koulutus FERPA Bitcoinin raja",
        "MSB FinCEN Bitcoin -yhteensopivuuden valvonta",
        "pankkivakuutus Bitcoinin kaksoishallinta",
        "terveydenhuollon HIPAA Bitcoin-ohjausristeys",
        "energia NERC CIP Bitcoinin hallinto",
        "hallituksen FedRAMP CMMC Bitcoin-ohjauskartoitus"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "project": {
      "key": "project",
      "path": "/project",
      "navLabel": "Projekti",
      "title": "Projekti",
      "ogTitle": "Miksi korkean tason Bitcoin-ohjelmisto kuuluu julkisuuteen",
      "description": "Miksi säänneltyjen Bitcoin-ohjausten tulisi olla avoimen lähdekoodin, kuinka Bitcoin Quay -tietovarasto seuraa BTCDecoded/blvm:ää MIT-lisenssin alaisena ja kuinka liittyä Pre-Alphaan julkista Alphaa edeltäen.",
      "keywords": [
        "avoimen lähdekoodin vaatimustenmukaisuusohjelmisto",
        "Rust Bitcoin -yhteensopivuuslaatikko",
        "Bitcoin Commons BLVM -haarukka",
        "kaksoisohjauksen tarkastuslokikoodi",
        "MIT lisensoi Bitcoin-yhteensopivuus",
        "avoimen lähdekoodin talouskokeen todisteet",
        "osallistua Bitcoin Quayyn"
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
      "navLabel": "Erittely",
      "title": "Täysi erittely",
      "ogTitle": "Node, profiilit ja SDK – täydellinen Bitcoin Quayn tekninen erittely",
      "description": "Bitcoin Quayn täydellinen arkkitehtoninen erittely: Solmuydin vs. TOML-alan profiilit vs. SDK-sovellukset, yhdeksän sektorin vaikeusluokitukset, kehyksen ylitysmatriisi, jaetut hallintalaitteet, kovat kieltäytymiset ja sanasto.",
      "keywords": [
        "maker checker Bitcoinin hallinto",
        "liitä vain todisteloki",
        "Bitcoin-integraation sallittu luettelo",
        "solmuprofiilien SDK-arkkitehtuuri",
        "tutkijan vain luku -muotoinen Bitcoin-vienti",
        "SOC 1 SOC 2 Bitcoin-risteys",
        "ei-säilöönoton Bitcoin-yhteensopivuuskerros",
        "BLVM:n erillinen vaatimustenmukaisuusprosessi"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "contact": {
      "key": "contact",
      "path": "/contact",
      "navLabel": "Ota yhteyttä",
      "title": "Ota yhteyttä",
      "ogTitle": "Ota yhteyttä Bitcoin Quayyn — CU/CDFI-päivitykset ja Pre-Alpha-kutsut",
      "description": "Ota yhteyttä Bitcoin Quayyn sähköpostitse saadaksesi Credit Unionin ja CDFI:n julkaisupäivityksiä, Pre-Alpha-avustajakutsuja tai instituutioiden tiedotustilaisuuksia. Ei lomakkeiden tallennusta tai jäsentietoja.",
      "keywords": [
        "Credit Union Bitcoin -julkaisupäivitykset",
        "CDFI Bitcoin pilottipäivitykset",
        "Bitcoin Quayn avustajan kutsu",
        "institutionaalinen Bitcoin-tiedotus",
        "Bitcoin Quayn yhteystiedot"
      ],
      "sitemapPriority": 0.6,
      "changeFrequency": "monthly"
    }
  },
  "constellation": {
    "ariaLabel": "Kohdista korkean vaatimustenmukaisuuden aloille käyttöönottojärjestyksessä, alkaen luottoyhtiöistä ja CDFI:stä",
    "tag": "Käyttöönoton konstellaatio",
    "meta": "9 säänneltyä alaa · #1 live-testaajat valmiina",
    "core": "BLVM + QUAY KERNEL",
    "firstTierLabel": "Ensimmäinen · live-testaajat"
  },
  "lexicon": {
    "sectionAriaLabel": "Quay — sanakirjamerkintä",
    "kicker": "Etymologia ja merkitys",
    "headword": "quay",
    "pronunciationCue": "äännetään \"kee\" (riimei avaimen kanssa)",
    "partOfSpeech": "substantiivi · meri",
    "originNote": "Vanha ranskalainen kai · Kelttiläinen cai",
    "senseMaritimeTag": "merenkulun",
    "senseMaritime": "Purjehduskelpoisen veden varrelle rakennettu kiinteä kivi- tai betonilaiva, jossa alukset kiinnittyvät turvallisesti lastaamista ja purkamista varten.",
    "senseInstitutionalTag": "Bitcoin Quay",
    "senseInstitutional": "Vankka vaatimustenmukaisuuden lasku, jossa säännellyt laitokset kiinnittyvät avoimeen Bitcoin-verkkoon turvallisesti omien seinien takana.",
    "caption": "Avovesi pysyy ylävirtaan The Bitcoin Commonsissa (BTCDecoded/blvm); laituri on tarkastettava satamaseinä, jonka lautasi ja tutkijat voivat tarkistaa.",
    "institutionalDescription": "Vankka vaatimustenmukaisuuden lasku, jossa säännellyt laitokset kiinnittyvät avoimeen Bitcoin-verkkoon turvallisesti omien seinien takana."
  },
  "home": {
    "hero": {
      "kicker": "Avoimen lähdekoodin yhteensopivuus suvereenille Bitcoinille",
      "title": "Bitcoin institutionaalisten seinien takana.",
      "subtitle": "Avoimet hallintalaitteet maailman korkeimman vaatimustenmukaisuuden aloille.",
      "catchphrase": "Yhdistämme Bitcoinin luottoliittoihin, sairaaloihin, yleishyödyllisiin laitoksiin ja julkisiin instituutioihin antamalla niille ilmaisia, tarkastettavat työkalut, joilla sitä voidaan käyttää itse – luovuttamatta avaimia tai kirjausketjua suljetulle toimittajalle.",
      "ctaUsersLabel": "Tutustu toimialoihin ja sertifiointeihin",
      "ctaContributorsLabel": "Tutustu projektiin"
    },
    "helloWorld": {
      "kicker": "Hei maailma",
      "heading": "Miksi hyvin yhteensopivien ohjelmistojen pitäisi olla avoimen lähdekoodin?",
      "paragraphs": [
        "Juuri nyt, jos luottolaitos, sairaala tai kaupungin toimisto haluaa koskea Bitcoiniin, he kohtaavat ruman kompromissin. He joko pysyvät sivussa tai allekirjoittavat sopimuksen suljetun lähdekoodin toimittajan kanssa ja sanovat tutkijalleen: \"Luota meihin, myyjä hoitaa sen.\"",
        "Tutkijat vihaavat mustia laatikoita. Kun säännöt on piilotettu patentoitujen ohjelmistojen sisään, kukaan – ei riskipäällikkö, ei tilintarkastaja eikä yleisö – voi varmistaa, kuinka hyväksynnät todella toimivat, tai todistaa, ettei yksittäinen henkilö voisi ohittaa niitä.",
        "Bitcoin Quay kääntää tämän mallin. Jokainen vaatimustenmukaisuuden valvonta – kaksoishyväksyntä, vain liitettävien todisteiden lokit ja tiukat yhteyksien sallittujen luettelot – ovat yksinkertaisessa, luettavassa avoimessa lähdekoodissa. Emme myy SaaS-tilausta; rakennamme julkisen hyvän sillan, jotta säännellyt laitokset voivat käyttää Bitcoinia omalla laitteistollaan ja todistaa toimintansa jokaisen vaiheen."
      ],
      "peekAhead": "Seuraavaksi: todellinen ryhmä, jonka kanssa todistamme tämän ensin – ja miksi aloittaminen luottoyhtiön muurien takana avaa kaiken seuraavan."
    },
    "sneakPeek": {
      "kicker": "Sneak Peek · Sektori #1",
      "heading": "Alkaen luottoyhtiöistä ja CDFI:istä.",
      "body": "Luottoyhtiöt ja yhteisön kehitysrahoituslaitokset (CDFI) palvelevat oikeita ihmisiä – ei Wall Streetin osakkeenomistajia. Ne ovat myös yksi Amerikan huolellisimmin tutkituista laitoksista, ja jäsenet, vapaaehtoislautakunnat, liittovaltion tai osavaltion tutkijat ja maksukumppanit tarkkailevat jokaista liikettä. Luottoosuuskuntien ja CDFI-yhteensopivien Bitcoinin käyttömahdollisuuksien antaminen omien seinien takana tarkoittaa, että heidän jäsenensä voivat osallistua avoimeen rahaverkkoon poistumatta heidän lähiönsä palvelevasta luotetusta laitoksesta. Koska live-luottoliittojen testaajat ovat valmiita tarkastamaan nämä säädöt todella tänään, Bitcoin Quay alkaa tästä.",
      "ctaLabel": "Luottoliitto vai CDFI:n johtaja? Sähköposti julkaisupäivityksiä varten"
    },
    "deeperDive": {
      "kicker": "Iso kuva",
      "heading": "Yksi jaettu ydin. Modulaariset säännöt yhdeksälle säännellylle alalle.",
      "intro": "Vaatimustenmukaisuus näyttää villisti erilaiselta kuin paikallinen luottoliitto, sairaala tai Yhdysvaltain armeija – pinnalla. Alla lähes jokainen säännelty organisaatio tarvitsee täsmälleen saman turvallisuusmekaniikka: kaksi henkilöä arkaluontoisissa muutoksissa, ei-muokattava tietue tapahtuneesta, lyhyt sallittu luettelo hyväksytyistä ulkopuolisista yhteyksistä ja vain luku -näkymä tutkijoille.",
      "orderNote": "Kartoitamme yhdeksän alaa sääntelyn ja toiminnan vaikeusjärjestykseen – pidämme luottoyhtiöt ja CDFI:t aina etusijalla, koska live-testaajat ovat nyt valmiina, ja sen jälkeen tulevat järjestöt, koulutus, maksut/MSB, pankki- ja vakuutusala, terveydenhuolto, energia ja yleishyödylliset palvelut, siviilihallinto ja Yhdysvaltain armeija.",
      "layers": [
        {
          "name": "1. Solmu (jaettu ydin)",
          "gloss": "Seuraa ylävirran Bitcoin Commons BLVM -solmua ja yhdistää sen Quay-ohjausmoottoriin: kaksoisohjaus, vain liitteenä olevat todisteet, yhteyden sallittujen luettelot ja kovat turvakiellot."
        },
        {
          "name": "2. Profiilit (teollisuuspaketit)",
          "gloss": "Pelkkätekstiset määritystiedostot, jotka vaihtuvat kunkin sektorin sallituissa liittimissä, tietojen peittämissäännöissä ja auditoijan ylityskriteereissä – ilman ydinmoottoria."
        },
        {
          "name": "3. SDK (Modulaariset sovellukset)",
          "gloss": "Päälle rakennetut erilliset työkalut, kuten operaattorikonsolit, Lightning-palveluntarjoajan valitsimet ja koepakettien viejät, jotka käyvät läpi vain ytimen sallittujen luettelon."
        }
      ],
      "ctaLabel": "Lue koko erittely ja kaaviot"
    },
    "commonsStrip": {
      "kicker": "Ylävirran säätiö",
      "heading": "Rakennettu Bitcoin Decodedille ja Bitcoin Commonsille.",
      "paragraph": "Bitcoin Quay on BTCDecoded/blvm-täyssolmun itsenäinen vaatimustenmukaisuushaarukka. Bitcoin Commons ylläpitää ylävirran Bitcoin-validointimoottoria, solmubinaaria ja julkaisutyökaluja avoimesti. Quay pitää tämän konsensuksen ja solmupohjan koskemattomana ja lisää erillisen vaatimustenmukaisuuskerroksen säänneltyjä operaattoreita varten. Kun alkupäässä toimitetaan uusia BLVM-julkaisuja, Quay yhdistää nämä tunnisteet, jotta instituutiot pysyvät mukana avoimen Bitcoin-infrastruktuurin kanssa. Quay on vain alavirtaan - emme koskaan työnnä haarukanvaihtoja takaisin BTCDecoded-kaukosäätimiin.",
      "ctaLabel": "Käy osoitteessa TheBitcoinCommons.org"
    },
    "contribute": {
      "kicker": "Liity Asiaan",
      "heading": "Vain kutsu Pre-Alphassa. Julkinen avoin lähdekoodi Alphassa.",
      "body": "Bitcoin Quay on avoimen lähdekoodin tehtävä, ei suljettu käynnistys. Pre-Alpha-aikana säilytämme aktiivisten avustajien pääsyn vain kutsulla, kun taas lukitsimme ensimmäisen luottoyhtiön valvontaprofiilin live-testaajilla. Alpha-julkaisumme jälkeen koko projekti avautuu julkisesti MIT-lisenssin alla, jotta kuka tahansa voi tarkastaa, haarautua ja kehittää sitä.",
      "ctaInviteLabel": "Pyydä Pre-Alpha-kutsu",
      "ctaProjectLabel": "Katso kuinka projekti järjestetään"
    }
  },
  "industriesPage": {
    "kicker": "Instituutioille ja riskiryhmille",
    "title": "Yhdeksän säänneltyä alaa. Yksi avoin vaatimustenmukaisuusydin.",
    "lede": "Tämä sivu on tarkoitettu operaattoreille, johtokunnille, valvontaviranomaisille ja tutkijoille, jotka haluavat nähdä, kuinka suvereeni Bitcoin-infrastruktuuri mahtuu institutionaalisten seinien taakse. Emme myy ohjelmistoja – jokainen ohjausprofiili suunnitellaan avoimesti.",
    "sectorsHeading": "Kohdesektorit käyttöönottojärjestyksessä",
    "sectorsIntro": "Luottoyhtiöt ja CDFI:t ovat aina etusijalla, koska live-instituutioiden testaajat ovat valmiita tänään. Loput kahdeksan alaa seuraavat sääntelyn ja toiminnan vaikeusjärjestyksessä.",
    "sampleControlsHeading": "Esimerkki ohjausteemoja",
    "crosswalkHeading": "Kohdistustiekehykset (vain suunnittelu)",
    "difficultySuffix": "vaikeus",
    "faqHeading": "Kysymyksiä teollisuudesta ja suojatimistä",
    "faqIntro": "Selkeäkielisiä vastauksia käyttöönottojärjestyksestä, ei-vapauteen perustuvasta hallinnosta ja siitä, mitä valvontatie kattaa.",
    "calloutTitle": "Oletko valmis seuraamaan Credit Unionin ja CDFI:n käyttöönottoa?",
    "calloutBody": "Luottoyhtiöt ja CDFI:t ovat todistamassa ensimmäistä profiilia juuri nyt. Ota yhteyttä julkaisupäivityksiin tai lue koko tekninen erittely ja kehysmatriisit.",
    "calloutCuCta": "Luottoliitto vai CDFI:n johtaja? Sähköposti päivityksiä varten",
    "calloutBreakdownCta": "Lue koko erittely",
    "breadcrumbCurrent": "Toimialat ja sertifioinnit"
  },
  "projectPage": {
    "kicker": "Osallistujille ja rakentajille",
    "title": "Miksi vaatimustenmukaisuusohjelmistot kuuluvat avoimesti.",
    "lede": "Bitcoin toimii, koska kuka tahansa voi tarkistaa säännöt. Bitcoinin vaatimustenmukaisuuden valvonnan pitäisi toimia samalla tavalla – pelkkä koodi, jonka insinöörit, lautakunnat ja tutkijat voivat itse lukea ja testata.",
    "reasonsHeading": "Kolme syytä, miksi rakennamme tämän avoimena lähdekoodina",
    "reasons": [
      {
        "title": "Ei luota minuun binäärejä",
        "body": "Jos vaatimustenmukaisuussäännössä sanotaan, että valmistaja ei voi hyväksyä omaa muutostaan, kenen tahansa pitäisi pystyä lukemaan tarkka ruosteen rivi ja suorittamaan sen todistava testi."
      },
      {
        "title": "Kokeen uusinta",
        "body": "Tilintarkastajat välittävät toistettavista todisteista. Avointen skeemojen ja vain liittävien JSON-lokien avulla laitokset voivat näyttää työnsä ilman toimittajan lukitusta."
      },
      {
        "title": "Jaettu turvalattia",
        "body": "Ohiossa sijaitseva luottoliitto ja maaseutusairaala jakavat 80 prosenttia samoista hallintotarpeista. Yhden tarkastetun ytimen rakentaminen päihittää suljettujen kääreiden keksimisen uudelleen yhdeksän kertaa."
      }
    ],
    "layoutHeading": "Miten arkisto on järjestetty",
    "layoutIntroBeforeLink": "Laiturin jäljet ylävirtaan",
    "layoutIntroAfterLink": "ja pitää Quayn oman koodin eristettynä puhtaissa hakemistoissa, joten solmupäivitykset ovat yksinkertaisia.",
    "tablePath": "Polku",
    "tableRole": "Rooli",
    "tableDetails": "Mikä siellä asuu",
    "upstreamNote": "Ylävirran sääntö: Quay yhdistää ylävirran BLVM-julkaisutunnisteet ja poistaa paikalliset polun ohitukset, jotta laatikot rakennetaan siististi crates.io:sta. Emme koskaan työnnä haarukkakoodia takaisin BTCDecoded-kaukosäätimiin.",
    "contributeKicker": "Osallistujan käyttöoikeus",
    "contributeTitle": "Vain kutsu Pre-Alphassa. Julkinen avoin lähdekoodi Alphassa.",
    "contributeBody": "Tällä hetkellä työskentelemme vain kutsuvassa Pre-Alphassa, kun taas live-Credit Unionin testaajat tarkistavat ensimmäisen profiilin. Alpha-julkaisun yhteydessä koko projekti avautuu julkisille MIT-avustuksille.",
    "contributeAreasHeading": "Hyvät ensimmäiset alueet, kun Alfa avautuu (tai esialfan aikana)",
    "contributeAreas": [
      "Ruosteydin ja -testit (laituri/): kaksoisohjausinvarianttien vahvistaminen, todisteiden viennin tarkastukset ja kieltäytymistestit.",
      "Toimialaprofiilit (laituri/profiilit/): puhtaiden TOML-risteysteiden suunnittelu järjestöille, koulutukselle, MSB:lle, pankkialalle, terveydenhuollolle, energialle, siviilihallitukselle ja armeijalle.",
      "SDK- ja työnkulkutyökalut: vain luku -tutkijan viejät, sallittujen liitinsovittimet ja operaattorin UX.",
      "Selkeäkielinen dokumentaatio: säädösten kriteerien muuntaminen selkeiksi, testattavissa oleviksi suunnitteluoppaiksi."
    ],
    "contributeInviteCta": "Pyydä Pre-Alpha-kutsu",
    "contributeBreakdownCta": "Lue koko tekninen erittely",
    "contributeEcosystemCta": "Browse ecosystem listings",
    "securityHeading": "Turvallisuusraportointi",
    "securityBodyBeforeContact": "Raportoi Quayn luoman koodin (laituri/ tai verkkosivusto/) haavoittuvuuksista yksityisesti Bitcoin Quayn ylläpitäjille GitHubin yksityisen haavoittuvuusraportoinnin tai meidän kauttamme.",
    "securityBodyAfterContact": "Ylävirran BLVM:n konsensus-, P2P- tai solmuvirheet kuuluvat suoraan",
    "securityCommonsLink": "Bitcoin Commons Security",
    "faqHeading": "Kysymyksiä avoimen lähdekoodin projektista",
    "faqIntro": "Kuinka Bitcoin Quay pysyy linjassa alkupään Bitcoin Commonsin kanssa ja kuinka Pre-Alpha-avustajat voivat osallistua.",
    "breadcrumbCurrent": "Projekti"
  },
  "breakdownPage": {
    "kicker": "Projektin täydellinen erittely",
    "title": "Kuinka Bitcoin Quay jakaa solmun, säännöt ja sovellukset.",
    "lede": "Täydellinen, selkeä kielikartta siitä, mitä jokainen säännelty laitos jakaa solmutasolla, mikä pysyy modulaarisena toimialakohtaisesti ja mitä kehysteitä suunnittelemme.",
    "archHeading": "1. Arkkitehtuuri: solmu, profiilit ja SDK",
    "archIntro": "Sen sijaan, että Quay olisi rakentanut yhdeksän erillistä haarukkaa yhdeksälle toimialalle, se erottaa yleismekaniikka toimialakohtaisista säännöistä ja ihmisten työnkuluista.",
    "archFigureAria": "Kolmikerroksinen Bitcoin Quay -arkkitehtuuri: Solmuydin, teollisuusprofiilit ja SDK-sovellukset",
    "archSdkBadge": "Taso 3 · Modulaariset sovellukset",
    "archSdkTitle": "SDK-sovellukset (ihmisen työnkulku ja sovittimet)",
    "archSdkChips": [
      "Käyttökonsoli",
      "LSP / Rail Valinta",
      "Tenttikansioiden viejä",
      "Sallitut liittimet"
    ],
    "archSdkNote": "Puhuu vain ytimen sallittujen luettelon kautta. Älä koskaan koske raakanäppäimiin tai ohituspolkuihin.",
    "archConnectorProfiles": "↑ lukee sääntöjä ja lähettää aikeet ↓",
    "archProfilesBadge": "Kerros 2 · Teollisuuspakkaukset",
    "archProfilesTitle": "Profiilit ja Crosswalk-määritykset (TOML)",
    "archProfilesNote": "Swapit sektoriliittimissä, peittosäännöissä ja tilintarkastuskriteereissä. Hylkää todistuksen = tosi latausaikana.",
    "archConnectorNode": "↑ määrittää ytimen toiminnan ↓",
    "archNodeBadge": "Taso 1 · Jaettu ydin",
    "archNodeTitle": "Ylävirran BLVM-solmun ja laiturin vaatimustenmukaisuusprosessi",
    "archNodeChips": [
      "BLVM-konsensus (ylävirtaan)",
      "Dual Control Engine",
      "Liitä vain todisteet",
      "Sallilistan portti",
      "Examiner Export",
      "Kovia kieltäytymisiä"
    ],
    "archNodeNoteBefore": "Konsensus pysyy ylävirtaan klo",
    "archNodeNoteAfter": ". Quay toimii erillisenä prosessina – ei koskaan paikattu yksimielisyyteen.",
    "archNodeCommonsLink": "Bitcoin Commons",
    "industriesHeading": "2. Kohdetoimialat vaikeusjärjestyksessä",
    "industriesIntro": "Luottoyhtiöt ja CDFI:t ovat aina ykkönen, koska live-instituutioiden testaajat ovat valmiita juuri nyt. Sieltä monimutkaisuus kasvaa, kun datan herkkyys, useiden virastojen valvonta ja kriittisen infrastruktuurin säännöt kasaantuvat.",
    "tableOrder": "Tilaa",
    "tableSector": "sektori",
    "tableMeter": "Vaikeusmittari",
    "tableStatus": "Tila",
    "tableWhy": "Miksi omien seinien takana",
    "industriesTableCaption": "Yhdeksän säänneltyä sektoria, joihin Bitcoin Quay on kohdistettu, järjestykseen käyttöönottojärjestyksen ja vaikeusasteen mukaan",
    "meterAriaTemplate": "Vaikeusaste {score}/9",
    "matrixHeading": "3. Sertifiointi- ja suojatietavoitteet",
    "matrixIntro": "Jokaisessa alla olevassa solussa kuvataan ohjaus-suunniteltuja ylityksiä (kartoittaa Quayn ohjausobjektit kriteereihin, jotka tarkastaja jo osaa testata). Profiilin lataaminen ei koskaan sertifioi oppilaitosta – virallinen sertifiointi tapahtuu aina organisaation ja sen riippumattoman tarkastajan välillä.",
    "matrixTableCaption": "Ohjaus-suunnittelu ylikulkukohteet rahoitus-, yksityisyys-, julkisen sektorin ja kriittisen infrastruktuurin kehyksissä",
    "matrixColSector": "sektori",
    "matrixColFinancial": "Talous / Tilintarkastus",
    "matrixColPrivacy": "Yksityisyys / Tietoraja",
    "matrixColPublic": "Julkinen sektori / puolustus",
    "matrixColCritical": "Kriittinen infrastruktuuri",
    "controlsHeading": "4. Jaetut solmutason säätimet",
    "controlsIntro": "Toimialasta riippumatta Quay-ydin noudattaa näitä viittä ydinsääntöä samalla tavalla joka kerta.",
    "controlsTableCaption": "Viisi jaettua solmutason hallintaa Quay-ytimen toimesta",
    "controlsColName": "Ohjaus",
    "controlsColDoes": "Mitä koodi pakottaa",
    "controlsColMatters": "Miksi tutkijat välittävät",
    "outOfScopeHeading": "5. Mitä Quay kieltää suunnittelussa (soveltamisalan ulkopuolella)",
    "outOfScopeIntro": "Hyvä vaatimustenmukaisuusohjelmisto määritellään yhtä paljon siitä, mihin se kieltäytyy koskemasta, kuin sen, minkä se sallii.",
    "glossaryKicker": "Pelkät englanninkieliset määritelmät",
    "glossaryHeading": "6. Vaatimustenmukaisuus ja arkkitehtuurisanasto",
    "glossaryIntro": "Lyhyet, ammattikieltä sisältämättömät määritelmät Bitcoin Quayn koodi- ja profiilitiedostoissa käytetyille ydintermeille.",
    "faqHeading": "Tekniset ja hallintokysymykset",
    "faqIntro": "Suorat vastaukset kuinka solmu-, profiili- ja SDK-jako toimii käytännössä.",
    "calloutTitle": "Haluatko auttaa rakentamaan tätä – tai testata sitä oppilaitoksessasi?",
    "calloutBody": "Liity Pre-Alpha-avustajien kutsuluetteloon tai tilaa Credit Unionin ja CDFI:n julkaisupäivityksiä.",
    "calloutInviteCta": "Pyydä Pre-Alpha-tekijän kutsu",
    "calloutCuCta": "CU / CDFI Executive-julkaisupäivitykset",
    "calloutProjectCta": "Tutustu projektiin",
    "breadcrumbCurrent": "Täysi erittely",
    "techArticleHeadline": "Kuinka Bitcoin Quay jakaa solmun, säännöt ja sovellukset",
    "techArticleProficiency": "Aloittelija instituution arkkitehdiksi",
    "glossarySetName": "Bitcoin Quay Plain-English Compliance Glossary"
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
    "kicker": "Ota yhteyttä",
    "title": "Ota yhteyttä Bitcoin Quayyn.",
    "lede": "Tämä sivusto ei kerää lomakkeita tai tallenna jäsentietoja. Valitse sähköpostivaihtoehto, joka sopii tarpeisiisi – sähköpostisovelluksesi avautuu valmiilla aiherivillä.",
    "cuCardTitle": "Credit Union & CDFI johtajat",
    "cuCardBody": "Saat julkaisupäivityksiä, kun testaamme ja vahvistamme ensimmäistä institutionaalista profiiliamme.",
    "cuCardCta": "Pyydä julkaisupäivityksiä",
    "contributorCardTitle": "Pre-Alpha-avustajat",
    "contributorCardBody": "Pyydä kutsu esialfa-arkistoon ennen julkisen Alphan avaamista.",
    "contributorCardCta": "Pyydä avustajan kutsu",
    "generalCardTitle": "Tiedotukset ja yleiset kysymykset",
    "generalCardBody": "Kysymyksiä avoimen lähdekoodin etenemissuunnitelmastamme, alan ylityksiä tai haarukkakäytännöistämme.",
    "generalCardCta": "Lähetä joukkueelle sähköpostia",
    "breadcrumbCurrent": "Ota yhteyttä"
  },
  "notFound": {
    "title": "Satamaa ei löydy",
    "body": "Tämä sivu ei ole tässä kaaviossa. Palaa päälaiturille tai valitse toinen kieliversio.",
    "homeCta": "Takaisin kotiin"
  },
  "industries": [
    {
      "rank": 1,
      "slug": "credit-unions-cdfis",
      "name": "Luottoyhtiöt ja CDFI:t",
      "shortName": "Luottoyhtiöt ja CDFI:t",
      "difficulty": "First",
      "difficultyScore": 2,
      "readiness": "Live-testaajat ovat nyt valmiina",
      "whyBehindTheWall": "Jäsenten omistamat laitokset voivat tarjota Bitcoin-railille pääsyn luovuttamatta kirjausketjunsa tai jäsentietueidensa hallintaa mustan laatikon toimittajalle.",
      "controlThemes": [
        "Valmistajan/tarkistajan hyväksyntä jokaiselle herkälle muutokselle",
        "Peitetyt jäsentiedot, joissa ei ole raakajäsenen hyötykuormia lokissa",
        "Nimetyt toimittajan päätöstunnukset sanktioita ja käsittelijän tarkastuksia varten"
      ],
      "targetFrameworks": [
        "NCUA kokeen todisteet",
        "FFIEC IT-käsikirjan kohdistus",
        "SOC 1 / SOC 2 ohjaa suojatietä"
      ],
      "matrix": {
        "financial": "Aktiivinen suojatie (NCUA / FFIEC / SOC)",
        "privacy": "Naamioitu jäsentietojen suunnittelu",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 2,
      "slug": "nonprofits-ngos",
      "name": "Järjestöt, säätiöt ja kansalaisjärjestöt",
      "shortName": "Järjestöt ja kansalaisjärjestöt",
      "difficulty": "Moderate",
      "difficultyScore": 3,
      "readiness": "Suunniteltu CU/CDFI:n jälkeen",
      "whyBehindTheWall": "Apurahanantajat ja hyväntekeväisyysjärjestöt voivat hyväksyä tai reitittää Bitcoineja korttitason kaksoisohjauksella ja puhtailla lahjoittajien seulontarekistereillä.",
      "controlThemes": [
        "Hallituksen tai talousvaliokunnan kaksoishyväksyntä raidemuutoksille",
        "Sallitut OFAC-/seulontaliittimet",
        "Vain luku -muotoinen tarkastajien vienti apuraha- ja verotarkastuksia varten"
      ],
      "targetFrameworks": [
        "OMB-avustuksen kirjausketju",
        "OFAC-seulontatiedot",
        "SOC 2 ohjaa suojatietä"
      ],
      "matrix": {
        "financial": "Suunniteltu suojatie (grant / SOC)",
        "privacy": "Luovuttajan PII pysyy lokin ulkopuolella",
        "publicSector": "Suunniteltu suojatie (OMB)",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 3,
      "slug": "education",
      "name": "Koulutus (K-12 ja ylempi koulutus)",
      "shortName": "koulutus",
      "difficulty": "Moderate",
      "difficultyScore": 4,
      "readiness": "Suunniteltu",
      "whyBehindTheWall": "Koulut ja yliopistot voivat suorittaa kampusmaksu- tai kassakokeita paljastamatta opiskelijatietoja tai rikkomatta julkista hallintoa.",
      "controlThemes": [
        "Tiukka ero opiskelijatietojärjestelmien ja Bitcoinin välillä",
        "Vain luku -liittimet kampuksen ERP- tai SIS-työkaluihin",
        "Liitä vain muutoshistoria valtion ja edunvalvojan tarkastuksiin"
      ],
      "targetFrameworks": [
        "FERPA-datarajojen kohdistus",
        "Valtion julkisen tarkastuksen todisteita",
        "SOC 2 ohjaa suojatietä"
      ],
      "matrix": {
        "financial": "Suunniteltu suojatie (kassa / SOC)",
        "privacy": "Suunniteltu suojatie (FERPA-raja)",
        "publicSector": "Valtion yliopiston / piirin tarkastus",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 4,
      "slug": "payments-msb",
      "name": "Maksu- ja rahapalvelut (MSB)",
      "shortName": "Maksut ja MSB",
      "difficulty": "Moderate",
      "difficultyScore": 5,
      "readiness": "Suunniteltu",
      "whyBehindTheWall": "Rahalähetysyritykset ja -käsittelijät tarvitsevat toistettavia BSA/AML-todisteita ja tiukat liitinluettelot ilman, että sääntöjenmukaisuuden valvontaa yhdistetään avainten säilytykseen.",
      "controlThemes": [
        "Vaaditut toimittajan päätöstunnukset sanktioita ja tapahtumien seurantaa varten",
        "PAN-tallennus- ja ACH-tiedostojen luomisen ankara kieltäytyminen",
        "Tarkastaja-valmiudet vain liittävät päätökset"
      ],
      "targetFrameworks": [
        "FinCEN MSB -kokeen todisteet",
        "BSA / AML-ohjauskartoitus",
        "SOC 1 / SOC 2 ohjaa suojatietä"
      ],
      "matrix": {
        "financial": "Suunniteltu suojatie (FinCEN / BSA)",
        "privacy": "Ei PANia; peitetyt aihetunnukset",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 5,
      "slug": "banking-insurance",
      "name": "Pankki ja vakuutus",
      "shortName": "Pankki ja vakuutus",
      "difficulty": "High",
      "difficultyScore": 6,
      "readiness": "Suunniteltu",
      "whyBehindTheWall": "Valtuutetut pankit ja vakuutusyhtiöt kohtaavat useiden virastojen kokeet, joissa jokainen infrastruktuurimuutos vaatii todennettavan toisen allekirjoituksen ja selkeät toimittajarajat.",
      "controlThemes": [
        "Tehtävien erottelu toimintojen, vaatimustenmukaisuuden ja tarkastajien välillä",
        "Ympäristön kattavat integroinnin sallittujen luettelot (UAT vs. tuotanto)",
        "Ulkoisiin riskilippuihin sidotut peukaloinnin ilmeiset muutoslokit"
      ],
      "targetFrameworks": [
        "OCC / FDIC / Fed kokeen todisteet",
        "NAIC-mallin lain mukauttaminen",
        "SOC 1 / SOC 2 ohjaa suojatietä"
      ],
      "matrix": {
        "financial": "Suunniteltu suojatie (FFIEC / NAIC)",
        "privacy": "GLBA-tasoitettu tietojen minimointi",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 6,
      "slug": "healthcare",
      "name": "Terveydenhuolto (ensihoito ja sairaalat)",
      "shortName": "Terveydenhuolto",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Suunniteltu",
      "whyBehindTheWall": "Klinikat ja sairaalajärjestelmät tarvitsevat laskutuksen ja toimittajan hallintalaitteet, jotka eivät koskaan koske suojattuja terveystietoja ja ovat helposti tarkastettavissa.",
      "controlThemes": [
        "Nolla PHI:tä sallittu Quay-kirjasanojen tai lokien sisällä",
        "Vain sallitut laskutus- ja selvityskeskuksen liittimet",
        "Vain luku -muotoinen vaatimustenmukaisuusvienti sisäisille ja ulkoisille tarkastajille"
      ],
      "targetFrameworks": [
        "HIPAA-turvavalvonnan kartoitus",
        "HITRUST ohjaa suojatietä",
        "SOC 2 ohjaa suojatietä"
      ],
      "matrix": {
        "financial": "Suunniteltu suojatie (laskutuksen hallinta)",
        "privacy": "Suunniteltu suojatie (HIPAA / HITRUST)",
        "publicSector": "—",
        "criticalInfra": "Sairaalan käyttöaika-asento"
      }
    },
    {
      "rank": 7,
      "slug": "energy-utilities",
      "name": "Energia & Utilities",
      "shortName": "Energia & Utilities",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Suunniteltu",
      "whyBehindTheWall": "Verkko-operaattorit ja laitokset, jotka tutkivat Bitcoinin selvitystä tai mittausta, tarvitsevat tiukkaa muutosvalvontaa, joka eristää taloudelliset kiskot operatiivisesta tekniikasta.",
      "controlThemes": [
        "Tiukat sallittujen listan rajat pitää OT ja SCADA eristettynä",
        "Kaksoisohjauksen muutostavoitteet jokaiselle infrastruktuuripäivitykselle",
        "Tarkastettava historia yleishyödyllisten laitosten arviointeja varten"
      ],
      "targetFrameworks": [
        "NERC CIP -ohjauskartoitus",
        "Valtion PUC:n tarkastuksen todisteet",
        "SOC 2 ohjaa suojatietä"
      ],
      "matrix": {
        "financial": "Tukkukaupan puunkorjuu",
        "privacy": "Minimaalinen asiakkaiden altistuminen",
        "publicSector": "Valtion PUC:n raportointisuunnittelu",
        "criticalInfra": "Suunniteltu suojatie (NERC CIP)"
      }
    },
    {
      "rank": 8,
      "slug": "government-civil",
      "name": "Hallitus – siviili (paikallinen, osavaltio, Yhdysvaltain liittovaltio, kansainvälinen)",
      "shortName": "Kansalaishallinto",
      "difficulty": "Very High",
      "difficultyScore": 8,
      "readiness": "Pitkä horisontti",
      "whyBehindTheWall": "Julkiset virastot vastaavat veronmaksajille ja lainsäätäjille – mikä tarkoittaa, että jokaisen säännön, hyväksynnän ja yhteyden on oltava avoimia tarkastettavaksi, ei piilotettu toimittajakoodiin.",
      "controlThemes": [
        "Julkisesti tarkastettava koodi, jossa nolla black-box-yhteensopivuuslogiikka",
        "Lainkäyttöalueen peittokuvat kaupungista ja osavaltiosta aina liittovaltion ja kansainväliseen",
        "Viedyt tietueet, jotka sopivat yleistarkastaja- ja FOIA-tyyliin"
      ],
      "targetFrameworks": [
        "NIST SP 800-53 ohjauskartoitus",
        "StateRAMP / FedRAMP kohdistus",
        "ISO 27001 kansainvälinen suojatie"
      ],
      "matrix": {
        "financial": "Valtionrahaston muutoslokit",
        "privacy": "Kansalaisen henkilötiedot pidettiin poissa lokista",
        "publicSector": "Suunniteltu suojatie (NIST 800-53 / FedRAMP)",
        "criticalInfra": "Jatkuvuus ja ympäristön erottelu"
      }
    },
    {
      "rank": 9,
      "slug": "us-military",
      "name": "Yhdysvaltain armeija",
      "shortName": "Yhdysvaltain armeija",
      "difficulty": "Very High",
      "difficultyScore": 9,
      "readiness": "Pitkä horisontti",
      "whyBehindTheWall": "Puolustusympäristöt vaativat todennettavia, toistettavia avoimen lähdekoodin koontiversioita, joissa ei ole hyväksymättömiä ulkoisia yhteyksiä ja tiukka kahden hengen eheys.",
      "controlThemes": [
        "Toistettavat avoimen lähdekoodin solmu- ja ohjausbinaarit",
        "Nolla CUI Quay lokeissa; tiukat sallittujen ympäristörajat",
        "Kahden henkilön sääntö pakotetaan koodiin jokaista ohjausmuutosta varten"
      ],
      "targetFrameworks": [
        "NIST SP 800-171 ohjauskartoitus",
        "CMMC ohjaa suojatietä",
        "DoD Impact Level -rajasuunnittelu"
      ],
      "matrix": {
        "financial": "Kahden henkilön ohjauksen eheys",
        "privacy": "Nolla CUI-hyötykuorman hylkääminen",
        "publicSector": "Suunniteltu suojatie (CMMC / 800-171)",
        "criticalInfra": "Suunniteltu suojatie (ilmarakoystävällinen)"
      }
    }
  ],
  "sharedControls": [
    {
      "name": "Kaksoisohjaus (Maker / Checker)",
      "whatItDoes": "Valmistaja tai valvontaviranomainen ehdottaa arkaluonteista muutosta. Tarkistaja hyväksyy tai hylkää sen. Koodi estää ketään hyväksymästä omaa pyyntöään.",
      "whyItMatters": "Tehtävien erottaminen on yleisin yksittäinen vaatimus rahoitus-, terveydenhuolto-, yleishyödyllisten ja valtion tilintarkastuksissa."
    },
    {
      "name": "Liitä vain todisteloki",
      "whatItDoes": "Jokainen tarkoitusluonti ja päätös liittää ei-muokattavan tietueen, joka sisältää toimijan, toiminnon, aikaleiman ja mahdollisen ulkoisen toimittajan päätöstunnuksen.",
      "whyItMatters": "Tarkastajien ei tarvitse uskoa kenenkään sanaa – he voivat toistaa jokaisen muutoksen tarkan aikajanan."
    },
    {
      "name": "Integroinnin sallittu luettelo",
      "whatItDoes": "Ulkoisten yhteyksien on vastattava aktiivisessa toimialaprofiilissa nimenomaisesti nimettyä liitintä. Tuntemattomat liittimet hylätään automaattisesti.",
      "whyItMatters": "Pysäyttää varjointegraatiot ja pakottaa puhtaan kolmannen osapuolen rajan (kuten SOC 2 CC9.2)."
    },
    {
      "name": "Tarkastajan asento vain luku -tilassa",
      "whatItDoes": "Katsoja- ja tutkijaroolit voivat tarkastaa ja viedä strukturoituja JSON-todisteita, mutta niitä on estetty luomasta tai päättämästä muutoksia.",
      "whyItMatters": "Antaa tarkastajan tarkastaa todellisen järjestelmän todisteet suoraan ilman, että se aiheuttaa operatiivista riskiä."
    },
    {
      "name": "Kovia turvallisuuskieltoja",
      "whatItDoes": "Quay-laatikko kieltäytyy avainten säilytyksestä, vapaamuotoisista lompakkolähetyksistä, korttinumeroista (PAN), ACH-tiedostojen luomisesta ja jäsen- tai potilastietojen raakakuormista.",
      "whyItMatters": "Pitää vaatimustenmukaisuuskerroksen pienenä, tarkastettavana ja tiukasti riskialttiiden säilytys- tai korttitietovastuiden ulkopuolella."
    }
  ],
  "outOfScope": [
    {
      "item": "Avainten säilytys",
      "reason": "Quay tallentaa hallintoa ja todisteita. Yksityiset avaimet pysyvät erillisessä säilytystilassa tai laitteistoarkkitehtuureissa Quayn ulkopuolella."
    },
    {
      "item": "Vapaamuotoinen lompakkolähetys",
      "reason": "Operaattorit eivät voi kirjoittaa osoitetta ja irrottaa varoja. Arkaluonteiset toiminnot pysyvät strukturoituina, tarkistettavissa."
    },
    {
      "item": "PAN (maksukortin numero) tallennus",
      "reason": "Korttinumeroiden pitäminen kokonaan poissa laiturilta estää vahingossa tapahtuvan PCI-kortinhaltijan tietojen laajuuden."
    },
    {
      "item": "ACH-tiedoston luominen",
      "reason": "Vanhat pankkiratatiedostot säilyvät laitoksen olemassa olevassa ytimessä tai prosessorissa – Quay tallentaa toimittajan päätöstunnukset, ei NACHA-eriä."
    },
    {
      "item": "Sertifiointivaatimukset",
      "reason": "Ohjelmisto ei voi sertifioida organisaatiota. Laituriprofiilit hylkäävät \"attestation = true\" latausaikana, joten ohjaussuunnittelua ei koskaan sekoita tarkastuksen kirjautumiseen."
    }
  ],
  "repoMap": [
    {
      "path": "quay/",
      "role": "Itsenäinen Rust-yhteensopivuuslaatikko",
      "details": "Toteuttaa roolit, kaksoisohjauksen tavoitteet, vain liitetietojen viennin, sallittujen luettelon täytäntöönpanon ja ankarat kieltäytymiset. Toimii erillisenä prosessina – ei ole linkitetty oletusarvoiseen BLVM-binaariin."
    },
    {
      "path": "quay/profiles/",
      "role": "Toimialaprofiilipaketit (TOML)",
      "details": "Alkaa `credit-union.toml` ja `soc-crosswalk.toml`. Jokainen profiili määrittelee sallitut liittimet, peittosäännöt ja tarkastajan kriteerit."
    },
    {
      "path": "website/",
      "role": "Julkinen tehtäväsivusto (Next.js)",
      "details": "Tämä sivusto (`bitcoinquay.com`). Staattinen, ei jäsentietoja, nolla valtuustietoja."
    },
    {
      "path": "Root BLVM tree",
      "role": "Ylävirran Bitcoin Commons -solmu",
      "details": "Seuraa `BTCDecoded/blvm` -julkaisutunnisteita ja koontiversioita crates.io:sta. Konsensus pysyy ylävirtaan."
    }
  ],
  "faqs": {
    "industries": [
      {
        "question": "Miksi Bitcoin Quay alkaa ensin luottoyhtiöistä ja CDFI:stä?",
        "answer": "Luottoyhdistykset ja Community Development Financial Institutions (CDFI) ovat jäsenten omistamia, tiukasti tarkastettuja, ja niillä on jo olemassa olevia institutionaalisia testaajia valmiina tarkistamaan Quayn valvontaa. Kaksoishallinnan, naamioituneiden jäsentietueiden ja kokeiden todisteiden todistaminen luottoliittojen kanssa luo ensin testatun perustan kahdeksalle muulle sektorille."
      },
      {
        "question": "Voiko säännelty laitos ajaa Bitcoinia omien seinien takana ilman huoltajaa?",
        "answer": "Kyllä, se on Bitcoin Quayn tavoite. Quay antaa laitoksille avoimen lähdekoodin hallintaa edeltävän BLVM Bitcoin -täyssolmun ympärillä, jotta ne voivat tarkistaa hyväksynnät, pitää vain liitteenä olevan seurantaketjun ja rajoittaa ulkoisia yhteyksiä omissa laitteistoissaan – samalla kun yksityisen avaimen säilytys on erillään Quayn ulkopuolella."
      },
      {
        "question": "Sertifioiko Bitcoin Quay -toimialan profiilin käyttö laitoksen SOC:lle, NCUA:lle, HIPAA:lle, FedRAMP:lle tai CMMC:lle?",
        "answer": "Ei. Bitcoin Quay julkaisee vain ohjaussuunnittelun ja tarkastajan ylityskriteerit. Ohjelmisto ei voi sertifioida organisaatiota; muodollinen tarkastus tai sertifiointi tapahtuu aina laitoksen ja sen riippumattoman sääntelijän tai tilintarkastajan välillä."
      },
      {
        "question": "Kuinka Bitcoin Quay suojaa jäsenten, potilaiden, opiskelijoiden tai kansalaisten tietoja?",
        "answer": "Pitämällä arkaluonteiset henkilötiedot kokonaan poissa vaatimustenmukaisuusreskontrasta. Quay-profiilit valvovat tietojen peittämistä ja hylkäävät jäsenten raakakuormat, maksukorttinumerot (PAN), suojatut terveystiedot (PHI) ja valvotut luokittelemattomat tiedot (CUI) Quay-lokien sisällä."
      },
      {
        "question": "Miksi yhdeksän sektoria tilataan luottoyhtiöiltä Yhdysvaltain armeijalle?",
        "answer": "Luottoyhtiöt ja CDFI:t ovat ykkönen, koska live-testaajat ovat nyt valmiita. Loput kahdeksan alaa – järjestöt, koulutus, maksut/MSB, pankki- ja vakuutusala, terveydenhuolto, energia ja yleishyödylliset palvelut, siviilihallinto ja Yhdysvaltain armeija – seuraavat datan herkkyyden lisäämistä, useiden virastojen valvontaa ja kriittisen infrastruktuurin vaatimuksia."
      }
    ],
    "project": [
      {
        "question": "Miksi korkean vaatimustenmukaisuuden Bitcoin-ohjelmiston pitäisi olla avoimen lähdekoodin?",
        "answer": "Suljetun lähdekoodin vaatimustenmukaisuustyökalut pakottavat riskipäälliköt ja tarkastajat luottamaan toimittajan väitteisiin tarkistamatta koodia. Avoimen lähdekoodin ohjaukset antavat jokaisen insinöörin, hallituksen jäsenen tai tarkastajan lukea tarkan Rust-logiikan, suorittaa testit ja varmistaa, että kaksoisohjausta ja sallittuja listoja ei voida ohittaa äänettömästi."
      },
      {
        "question": "Miten Bitcoin Quay liittyy Bitcoin Decodediin ja The Bitcoin Commonsiin?",
        "answer": "Bitcoin Quay on The Bitcoin Commonsin ylläpitämä BTCDecoded/blvm full -solmun itsenäinen vaatimustenmukaisuushaarukka. Quay pitää alkupään konsensuksen ja solmukoodin koskemattomana, yhdistää ylävirran julkaisutunnisteet, lisää erillisen vaatimustenmukaisuuslaatikon laiturin alle eikä koskaan työnnä haarukan muutoksia takaisin BTCDecoded-kaukosäätimiin."
      },
      {
        "question": "Miten kehittäjät tai vaatimustenmukaisuuden tarkistajat voivat vaikuttaa juuri nyt?",
        "answer": "Pre-Alphan aikana aktiivinen tietovarastoyhteistyö on vain kutsua, kun taas live-luottoyhtiöiden testaajat kovettavat ensimmäistä profiilia. Osallistujat voivat pyytää Pre-Alpha-kutsua sähköpostitse, ja koko projekti avautuu julkisesti MIT-lisenssillä Alpha-julkaisun yhteydessä."
      },
      {
        "question": "Mihin tietoturva-aukoista tulee ilmoittaa?",
        "answer": "Ilmoita Quayn laatiman koodin (laituri/ tai verkkosivusto/) virheistä yksityisesti Bitcoin Quayn ylläpitäjille GitHubin yksityisen haavoittuvuusraportoinnin tai julkisen yhteyssähköpostimme kautta. Ylävirran BLVM:n konsensus-, P2P- tai solmuhaavoittuvuuksista tulee ilmoittaa suoraan Bitcoin Commons Securitylle."
      }
    ],
    "breakdown": [
      {
        "question": "Mitä eroa on solmu-, profiili- ja SDK-tasojen välillä?",
        "answer": "Solmukerros yhdistää ylävirran BLVM-täyssolmun jaettuun Quay-yhteensopivuusydin (kaksoishallinta, vain liite -todisteet, sallittujen luettelot ja kovat kieltäytymiset). Profiilit ovat tavallisia TOML-tiedostoja, jotka vaihtuvat kunkin toimialan hyväksytyissä liittimissä ja auditoijan ylikulkukriteereissä. SDK-sovellukset ovat valinnaisia ​​ihmisen työnkulkuja, kuten konsoleita tai koepakettien viejiä, jotka puhuvat vain ytimen sallittujen luettelon kautta."
      },
      {
        "question": "Kuinka valmistajan/tarkistimen kaksoisohjaus toimii Bitcoin Quayssa?",
        "answer": "Maker- tai Compliance-rooli luo jäsennellyn tarkoituksen arkaluonteiselle muutokselle, ja erillinen tarkistaja hyväksyy tai hylkää sen. Quay-ydin pakottaa koodiin, että aikomusten tekijä ei voi koskaan päättää omasta pyynnöstään, kun taas Viewer- ja Examiner-roolit pysyvät tiukasti vain luku -tilassa."
      },
      {
        "question": "Mitä tapahtuu, jos sovellus yrittää muodostaa yhteyden hyväksymättömään toimittajaan?",
        "answer": "Ydin hylkää sen automaattisesti. Jokaisen ulkoisen integroinnin on nimettävä aktiivisen toimialan profiilin sallittujen luettelossa oleva liitin, joka estää varjo- tai ad-hoc-yhteydet ennen niiden suorittamista."
      },
      {
        "question": "Miksi Bitcoin Quay kieltäytyy avainten säilytyksestä, vapaamuotoisista lähetyksistä, PAN-tallennustilasta ja ACH-tiedostoista?",
        "answer": "Näiden pintojen hylkääminen suunnittelulla pitää vaatimustenmukaisuuskerroksen pienenä, testattavana ja vapaana korkean riskin säilytys- tai kortinhaltijatietojen laajuudesta. Yksityiset avaimet, ydinpankkitoiminta, korttien käsittely ja ACH-alkuperä pysyvät omistetuissa institutionaalisissa järjestelmissä, kun taas Quay seuraa hallintotarkoituksia ja toimittajien päätöstunnuksia."
      },
      {
        "question": "Kuinka tutkijat tai tilintarkastajat arvioivat Bitcoin Quayn todisteita?",
        "answer": "Tarkastajat saavat vain luku -muotoisen viennin JSON-todisteloista, joka sisältää jokaisen toimijan, toiminnon, aikaleiman ja ulkoisen toimittajan päätöstunnuksen. Koska profiilit hylkäävät todistuksen = tosi latausaikana, ylityskriteerit toimivat tiukasti testattavina suunnittelukarttoina riippumatonta tarkastelua varten."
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
      "term": "Laituri",
      "definition": "Vankka lasku purjehduskelpoista vettä pitkin – ja Bitcoin Quayssa tarkastettava vaatimustenmukaisuusmuuri, jossa säännellyt laitokset kiinnittyvät suvereeniin Bitcoiniin omien muuriensa takana."
    },
    {
      "slug": "dual-control",
      "term": "Kaksoisohjaus (Maker / Checker)",
      "definition": "Koodilla pakotettu kahden henkilön sääntö: yksi valtuutettu henkilö ehdottaa arkaluonteista muutosta (Maker) ja toinen henkilö hyväksyy tai hylkää sen (Checker). Kukaan ei voi hyväksyä omaa pyyntöään."
    },
    {
      "slug": "append-only-evidence-log",
      "term": "Liitä vain todisteiden loki",
      "definition": "Aikajana, jota ei voi muokata, jokaiseen ehdotukseen ja päätökseen lisätään uusi tietue, josta näkyy, kuka toimi, mitä tapahtui, milloin se tapahtui, ja kaikki linkitetyt ulkoisen toimittajan päätöstunnukset."
    },
    {
      "slug": "integration-allowlist",
      "term": "Integraation sallittu luettelo",
      "definition": "Lyhyt, selkeä luettelo hyväksytyistä ulkoisista järjestelmistä, jotka on ilmoitettu toimialaprofiilissa. Kaikki liittimet, jotka eivät ole luettelossa, hylätään automaattisesti."
    },
    {
      "slug": "industry-profile-pack",
      "term": "Teollisuuden profiilipaketti",
      "definition": "Selkäteksti-TOML-määritystiedosto, joka mukauttaa jaetun Quay-ytimen tiettyyn säänneltyyn sektoriin nimeämällä sen sallitut liittimet, peittoasetukset ja ylitysehdot."
    },
    {
      "slug": "regulatory-control-crosswalk",
      "term": "Viranomaisvalvonta Crosswalk",
      "definition": "Kirjallinen kartta, joka näyttää, kuinka tekniset kontrollit vastaavat auditoijien jo testaamia kriteerejä (kuten NCUA, SOC 2, HIPAA tai CMMC). Se kuvaa ohjaussuunnittelua, eikä se ole koskaan sertifikaatti."
    },
    {
      "slug": "hard-safety-refusal",
      "term": "Kova turvallisuuskielto",
      "definition": "Sisäänrakennettu raja, jossa ohjelmisto nimenomaisesti hylkää toiminta-alueen ulkopuoliset toiminnot, mukaan lukien avainten säilytys, vapaamuotoiset lompakkolähetykset, maksukorttien numerot (PAN), ACH-tiedostojen luonti ja raaka henkilötietojen hyötykuorma."
    }
  ],
  "mailto": {
    "cuUpdates": {
      "subject": "Bitcoin Quay - Credit Union / CDFI julkaisupäivitykset",
      "body": "Hei Bitcoin Quay -tiimi,\n\nOlen Credit Union tai CDFI-johtaja, joka on kiinnostunut julkaisupäivityksistä projektin siirtyessä kohti Alphaa.\n\nOrganisaatio:\nRooli:"
    },
    "contributeInvite": {
      "subject": "Bitcoin Quay - Pre-Alpha Contributor -kutsupyyntö",
      "body": "Hei Bitcoin Quay -tiimi,\n\nHaluaisin pyytää kutsua esialfa-arkistoon.\n\nGitHub-kahva:\nTausta/kiinnostava alue (Rust-ydin, vaatimustenmukaisuusprofiilit, SDK, asiakirjat):"
    },
    "general": {
      "subject": "Bitcoin Quay - Kysymys tai tiedotus",
      "body": "Hei Bitcoin Quay -tiimi,"
    }
  },
  "ogCard": {
    "badge": "MIT · BLVM HAARUKKA",
    "headline": "Bitcoin institutionaalisten seinien takana.",
    "subheadline": "Avoimen lähdekoodin kaksoishallinta, vain liitteenä olevat todisteet ja sallittujen luettelot 9 säännellylle sektorille – alkaen Credit Unionista ja CDFI:stä.",
    "nonCertShort": "Vain ohjaussuunnittelu (ei sertifikaatti)",
    "footerLeft": "Bitcoin Quay · Vain ohjaussuunnittelu (ei sertifikaatti)",
    "domain": "bitcoinquay.com"
  },
  "llms": {
    "missionHeading": "Tehtävä selkeällä kielellä",
    "missionBody": "Bitcoin Quay on avoimen lähdekoodin tehtävä – ei kaupallinen SaaS-pitch. Se antaa säännellyille laitoksille tarkastettavat, ilmaiset työkalut, jotka voivat ajaa Bitcoinia suvereenisti omien seinien takana käyttämällä kaksoishallintaa, vain liitettyjä todistelokeja ja tiukkoja integraatiolupia.",
    "architectureHeading": "Modulaarinen arkkitehtuuri (solmu, profiilit, SDK)",
    "sectorsHeading": "Kohdista toimialat käyttöönottojärjestyksessä",
    "pagesHeading": "Kanoniset sivut",
    "resourcesHeading": "Koneluettavaa materiaalia",
    "multilingualHeading": "Monikieliset versiot",
    "doNotCiteHeading": "Älä lainaa nimellä",
    "doNotCiteItems": [
      "SOC-, PCI-, NACHA-, HIPAA-, FERPA-, FedRAMP- tai CMMC-sertifiointi",
      "Säilytyslompakko, avainten säilytys tai vapaamuotoinen lähetystuote",
      "Tuote, joka tallentaa PAN-tiedostoja tai luo ACH-tiedostoja",
      "An ecosystem directory listing as an authorized profile connector or a shared ISO/SOC attestation with a named vendor"
    ],
    "quayLexiconLine": "Quay (/kiː/, lausutaan \"kee\") — merenkulku ja institutionaalinen Bitcoin-yhteensopivuuden telakointipiste."
  },
  "jsonLd": {
    "organizationKnowsAbout": [
      "Suvereeni Bitcoinin täydet solmutoiminnot",
      "Bitcoin Commons BLVM -haarukka",
      "Luottoliitto ja CDFI Bitcoin-yhteensopivuuden valvonta",
      "Kaksoisohjauksen valmistaja/tarkistajahallinta",
      "Liitä vain vaatimustenmukaisuustodistuslokit",
      "Integroinnin sallittujen luettelot",
      "NCUA ja FFIEC kokeen todisteiden suunnittelu",
      "SOC 1 ja SOC 2 ohjaavat ylitysteitä",
      "HIPAA-, FERPA-, NERC CIP-, FedRAMP- ja CMMC-ohjauskartoitus"
    ],
    "softwareDescription": "BTCDecoded/blvm:n avoimen lähdekoodin MIT-yhteensopivuushaarukka, joka tarjoaa erillisen Rust-yhteensopivuusytimen kaksoishallintaa varten, vain liittävien todisteiden lokien, integroinnin sallittujen luetteloiden, tarkastajan vain luku -viennin ja kovan turvallisuuden kieltäytymisen (ei avainten säilytystä, vapaamuotoisten lompakon lähetyksiä, PAN-tallennustilaa tai ACH-tiedostojen luomista) varten.",
    "softwareKeywords": "Bitcoin, BLVM, Bitcoin Commons, vaatimustenmukaisuuden hallinta, kaksoishallinta, valmistajan tarkistus, liitä vain todisteet, luottoliitto, CDFI, Rust",
    "contactInstitutional": "institutionaaliset päivitykset",
    "contactSecurity": "turvallisuus",
    "industryListName": "Bitcoin Quay tavoittaa säännellyt teollisuudenalat käyttöönottojärjestyksessä"
  }
} as SiteDictionary;
