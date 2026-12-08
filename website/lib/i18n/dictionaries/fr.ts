import type { SiteDictionary } from "@/lib/i18n/types";

export const frDictionary: SiteDictionary = {
  "locale": "fr",
  "siteTagline": "Contrôles de conformité open source pour le Bitcoin souverain derrière les murs institutionnels.",
  "description": "Bitcoin Quay est un fork open source du nœud Bitcoin Commons BLVM. Il donne aux industries hautement conformes – à commencer par les coopératives de crédit et les CDFI – les contrôles ouverts dont elles ont besoin pour gérer Bitcoin de manière souveraine derrière leurs propres murs.",
  "nonCertificationNotice": "Conception de contrôle uniquement. Bitcoin Quay est en cours de développement actif, n'est pas destiné aux données des membres de production ou des clients, et n'est pas une certification SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP ou CMMC.",
  "difficultyLabels": {
    "First": "D'abord",
    "Moderate": "Modéré",
    "High": "Élevé",
    "Very High": "Très élevé"
  },
  "shell": {
    "skipLink": "Passer au contenu principal",
    "wordmarkBitcoin": "Bitcoin",
    "wordmarkQuay": "QUAI",
    "nav": {
      "home": "Accueil",
      "industries": "Secteurs",
      "project": "Projet",
      "ecosystem": "Ecosystem",
      "breakdown": "Répartition",
      "contact": "Contacter"
    },
    "footBrand": "Licence MIT. Fork de conformité indépendant de BTCDecoded/blvm. L'accès des contributeurs pré-Alpha se fait sur invitation uniquement ; open source public chez Alpha.",
    "footNotice": "Conception de contrôle uniquement. Bitcoin Quay est en cours de développement actif, n'est pas destiné aux données des membres de production ou des clients, et n'est pas une certification SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP ou CMMC.",
    "footLinks": {
      "industries": "Secteurs",
      "project": "Projet",
      "ecosystem": "Ecosystem",
      "breakdown": "Répartition",
      "contact": "Contacter",
      "commons": "Les communs Bitcoin",
      "sitemap": "Plan du site",
      "llms": "Résumé du LLM"
    }
  },
  "switcher": {
    "heroAriaLabel": "Éditions dans la langue du site",
    "heroLabel": "13 langues",
    "headerAriaLabel": "Choisir la langue",
    "headerMenuId": "en-tête-lang-menu",
    "footerAriaLabel": "Répertoire des langues"
  },
  "breadcrumbs": {
    "ariaLabel": "Fil d'Ariane",
    "home": "Accueil"
  },
  "faqSection": {
    "kicker": "Questions et réponses",
    "defaultHeading": "Questions courantes",
    "defaultIntro": "Des réponses directes dans un anglais simple, alignées sur notre documentation de conception de contrôle."
  },
  "routes": {
    "home": {
      "key": "home",
      "path": "/",
      "navLabel": "Accueil",
      "title": "Bitcoin Quay – Contrôles ouverts pour le Bitcoin souverain",
      "ogTitle": "Bitcoin derrière les murs institutionnels – contrôles ouverts pour Bitcoin souverain",
      "description": "Bitcoin Quay est un fork open source du nœud Bitcoin Commons BLVM. Il donne aux industries hautement conformes – à commencer par les coopératives de crédit et les CDFI – les contrôles ouverts dont elles ont besoin pour gérer Bitcoin de manière souveraine derrière leurs propres murs.",
      "keywords": [
        "Quai Bitcoin",
        "Conformité souveraine au Bitcoin",
        "Gouvernance Bitcoin open source",
        "Bitcoin derrière les murs institutionnels",
        "Fourche de conformité BLVM",
        "Fourche Bitcoin Commons",
        "Nœud Bitcoin de la coopérative de crédit",
        "Infrastructure CDFI Bitcoin",
        "Approbations Bitcoin à double contrôle"
      ],
      "sitemapPriority": 1,
      "changeFrequency": "weekly"
    },
    "industries": {
      "key": "industries",
      "path": "/industries",
      "navLabel": "Secteurs",
      "title": "Secteurs et certifications",
      "ogTitle": "Neuf secteurs hautement conformes sur un noyau Bitcoin ouvert",
      "description": "Explorez les neuf secteurs réglementés cibles de Bitcoin Quay, à commencer par les coopératives de crédit et les CDFI, ainsi que les passages pour piétons de contrôle pour NCUA, SOC, FERPA, FinCEN, HIPAA, NERC CIP, FedRAMP et CMMC. Conception de contrôle uniquement.",
      "keywords": [
        "Bitcoin pour les coopératives de crédit",
        "Infrastructure CDFI Bitcoin",
        "Nœud Bitcoin de preuve d'examen NCUA",
        "Gouvernance Bitcoin à but non lucratif",
        "éducation FERPA Limite Bitcoin",
        "Contrôles de conformité MSB FinCEN Bitcoin",
        "bancaire assurance Bitcoin double contrôle",
        "passage pour piétons de contrôle HIPAA Bitcoin des soins de santé",
        "énergie NERC CIP Gouvernance Bitcoin",
        "cartographie du contrôle Bitcoin du gouvernement FedRAMP CMMC"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "project": {
      "key": "project",
      "path": "/project",
      "navLabel": "Projet",
      "title": "Le projet",
      "ogTitle": "Pourquoi les logiciels Bitcoin hautement conformes doivent être dévoilés",
      "description": "Pourquoi les contrôles Bitcoin réglementés devraient être open source, comment le référentiel Bitcoin Quay suit BTCDecoded/blvm sous la licence MIT et comment rejoindre Pre-Alpha avant l'Alpha publique.",
      "keywords": [
        "logiciel de conformité open source",
        "Caisse de conformité Rust Bitcoin",
        "Fourche Bitcoin Commons BLVM",
        "code du journal d'audit à double contrôle",
        "Conformité Bitcoin sous licence MIT",
        "preuves d'examen financier open source",
        "contribuer à Bitcoin Quay"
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
      "navLabel": "Répartition",
      "title": "Répartition complète",
      "ogTitle": "Nœud, profils et SDK – ventilation technique complète de Bitcoin Quay",
      "description": "Répartition architecturale complète de Bitcoin Quay : noyau de nœud, profils industriels TOML et applications SDK, classement de difficulté en neuf secteurs, matrice de concordance du cadre, contrôles partagés, refus catégoriques et glossaire.",
      "keywords": [
        "Maker Checker Gouvernance Bitcoin",
        "journal des preuves en annexe uniquement",
        "Liste autorisée d'intégration Bitcoin",
        "Architecture du SDK de profils de nœuds",
        "examinateur en lecture seule Exportation Bitcoin",
        "SOC 1 SOC 2 Passage pour piétons Bitcoin",
        "couche de conformité Bitcoin non dépositaire",
        "Processus de conformité séparé BLVM"
      ],
      "sitemapPriority": 0.9,
      "changeFrequency": "monthly"
    },
    "contact": {
      "key": "contact",
      "path": "/contact",
      "navLabel": "Contacter",
      "title": "Contacter",
      "ogTitle": "Contactez Bitcoin Quay – Mises à jour CU/CDFI et invitations pré-Alpha",
      "description": "Contactez Bitcoin Quay par e-mail pour les mises à jour des versions de Credit Union et CDFI, les invitations de contributeurs pré-Alpha ou les briefings institutionnels. Pas de stockage de formulaire ni de données de membre.",
      "keywords": [
        "Mises à jour de la version Bitcoin de la Credit Union",
        "Mises à jour du pilote CDFI Bitcoin",
        "Invitation de contributeur Bitcoin Quay",
        "briefing institutionnel Bitcoin",
        "Contacter Bitcoin Quay"
      ],
      "sitemapPriority": 0.6,
      "changeFrequency": "monthly"
    }
  },
  "constellation": {
    "ariaLabel": "Cibler les secteurs à haute conformité par ordre de déploiement, en commençant par les coopératives de crédit et les CDFI",
    "tag": "Constellation de déploiement",
    "meta": "9 secteurs réglementés · Les testeurs en direct n°1 sont prêts",
    "core": "BLVM + QUAY NOYAU",
    "firstTierLabel": "Premier · testeurs en direct"
  },
  "lexicon": {
    "sectionAriaLabel": "Quai — entrée de dictionnaire",
    "kicker": "Étymologie et signification",
    "headword": "quay",
    "pronunciationCue": "prononcé \"kee\" (rime avec clé)",
    "partOfSpeech": "nom · maritime",
    "originNote": "Vieux kai français · Cai celtique",
    "senseMaritimeTag": "maritime",
    "senseMaritime": "Un débarcadère solide en pierre ou en béton construit le long des eaux navigables où les navires s'amarrent en toute sécurité pour charger et décharger.",
    "senseInstitutionalTag": "Quai Bitcoin",
    "senseInstitutional": "L’atterrissage de conformité solide où les institutions réglementées s’amarrent au réseau Bitcoin ouvert en toute sécurité derrière leurs propres murs.",
    "caption": "L'eau libre reste en amont au Bitcoin Commons (BTCDecoded/blvm) ; le quai est le mur du port inspectable que votre conseil et les examinateurs peuvent vérifier.",
    "institutionalDescription": "L’atterrissage de conformité solide où les institutions réglementées s’amarrent au réseau Bitcoin ouvert en toute sécurité derrière leurs propres murs."
  },
  "home": {
    "hero": {
      "kicker": "Conformité open source pour Bitcoin souverain",
      "title": "Bitcoin derrière les murs institutionnels.",
      "subtitle": "Contrôles ouverts pour les secteurs les plus conformes au monde.",
      "catchphrase": "Nous faisons le lien entre Bitcoin et les coopératives de crédit, les hôpitaux, les services publics et les institutions publiques en leur fournissant des outils gratuits et inspectables pour l'exécuter eux-mêmes, sans confier les clés ou la piste d'audit à un fournisseur fermé.",
      "ctaUsersLabel": "Explorez les secteurs et les certifications",
      "ctaContributorsLabel": "Découvrez le projet"
    },
    "helloWorld": {
      "kicker": "Bonjour tout le monde",
      "heading": "Pourquoi les logiciels hautement conformes devraient-ils être open source ?",
      "paragraphs": [
        "À l’heure actuelle, si une coopérative de crédit, un hôpital ou un bureau municipal veut toucher au Bitcoin, ils sont confrontés à un horrible compromis. Soit ils restent à l'écart, soit ils signent un contrat avec un fournisseur de sources fermées et disent à leur examinateur : « Faites-nous confiance, le fournisseur s'en charge ».",
        "Les examinateurs détestent les boîtes noires. Lorsque les règles sont cachées dans un logiciel propriétaire, personne (ni le responsable des risques, ni l'auditeur, ni le public) ne peut vérifier le fonctionnement réel des approbations ou prouver qu'une seule personne ne pourrait pas les contourner.",
        "Bitcoin Quay renverse ce modèle. Chaque contrôle de conformité (double approbation, journaux de preuves en annexe uniquement et listes autorisées de connexion strictes) réside dans un code open source simple et lisible. Nous ne vendons pas d'abonnement SaaS ; nous construisons un pont vers le bien public afin que les institutions réglementées puissent exécuter Bitcoin sur leur propre matériel et prouver chaque étape de leur fonctionnement."
      ],
      "peekAhead": "Ensuite : le groupe du monde réel avec lequel nous le prouvons en premier – et pourquoi commencer derrière les murs des coopératives de crédit ouvre tout ce qui suit."
    },
    "sneakPeek": {
      "kicker": "Aperçu · Secteur #1",
      "heading": "À commencer par les coopératives de crédit et les CDFI.",
      "body": "Les coopératives de crédit et les institutions financières de développement communautaire (CDFI) existent pour servir de vraies personnes, et non les actionnaires de Wall Street. Ils font également partie des institutions les plus soigneusement examinées en Amérique, avec des membres, des conseils d'administration bénévoles, des examinateurs fédéraux ou étatiques et des partenaires de paiement qui surveillent tous chaque mouvement. Donner aux coopératives de crédit et aux CDFI un accès conforme au Bitcoin derrière leurs propres murs signifie que leurs membres peuvent participer à un réseau monétaire ouvert sans quitter l'institution de confiance qui dessert leur quartier. Parce que les testeurs en direct des coopératives de crédit sont prêts à soumettre ces contrôles à un véritable examen aujourd'hui, c'est là que commence Bitcoin Quay.",
      "ctaLabel": "Dirigeant de coopérative de crédit ou de CDFI ? E-mail pour les mises à jour de version"
    },
    "deeperDive": {
      "kicker": "La grande image",
      "heading": "Un noyau partagé. Des règles modulaires pour neuf secteurs réglementés.",
      "intro": "En apparence, la conformité est très différente d'une coopérative de crédit locale à un hôpital en passant par l'armée américaine. En dessous, presque toutes les organisations réglementées ont besoin exactement des mêmes mécanismes de sécurité : deux personnes chargées des changements sensibles, un enregistrement non modifiable de ce qui s'est passé, une courte liste autorisée de connexions externes approuvées et une vue en lecture seule pour les examinateurs.",
      "orderNote": "Nous cartographions neuf secteurs par ordre de difficulté réglementaire et opérationnelle, en gardant toujours les coopératives de crédit et les CDFI en premier car les testeurs en direct sont déjà prêts, suivis par les organisations à but non lucratif, l'éducation, les paiements/MSB, la banque et l'assurance, la santé, l'énergie et les services publics, le gouvernement civil et l'armée américaine.",
      "layers": [
        {
          "name": "1. Nœud (noyau partagé)",
          "gloss": "Suit le nœud Bitcoin Commons BLVM en amont et l'associe au moteur de contrôle Quay : double contrôle, ajout de preuves uniquement, listes d'autorisation de connexion et refus de sécurité stricts."
        },
        {
          "name": "2. Profils (Packs Industrie)",
          "gloss": "Fichiers de configuration en texte brut qui échangent les connecteurs autorisés, les règles de masquage des données et les critères de concordance des auditeurs de chaque secteur, sans jamais bifurquer le moteur principal."
        },
        {
          "name": "3. SDK (applications modulaires)",
          "gloss": "Des outils distincts construits sur le dessus, comme les consoles d'opérateur, les sélecteurs de fournisseurs Lightning et les exportateurs de paquets d'examen, qui ne communiquent que via la liste verte du noyau."
        }
      ],
      "ctaLabel": "Lire la répartition complète et les graphiques"
    },
    "commonsStrip": {
      "kicker": "Fondation amont",
      "heading": "Construit sur Bitcoin Decoded et Bitcoin Commons.",
      "paragraph": "Bitcoin Quay est un fork de conformité indépendant du nœud complet BTCDecoded/blvm. Bitcoin Commons maintient le moteur de validation Bitcoin en amont, le binaire de nœud et les outils de publication ouverts. Quay préserve ce consensus et cette base de nœuds intacts et ajoute une couche de conformité distincte pour les opérateurs réglementés. Au fur et à mesure que l'amont expédie de nouvelles versions de BLVM, Quay fusionne ces balises afin que les institutions restent alignées sur l'infrastructure Bitcoin ouverte. Quay est uniquement en aval : nous ne renvoyons jamais les modifications de fork aux télécommandes BTCDecoded.",
      "ctaLabel": "Visitez TheBitcoinCommons.org"
    },
    "contribute": {
      "kicker": "Rejoignez la cause",
      "heading": "Sur invitation uniquement dans la pré-alpha. Open source public chez Alpha.",
      "body": "Bitcoin Quay est une mission open source, pas une startup fermée. Pendant la pré-Alpha, nous maintenons l'accès des contributeurs actifs sur invitation uniquement pendant que nous verrouillons le premier profil de contrôle de coopérative de crédit avec des testeurs en direct. Lors de notre version Alpha, le projet complet s'ouvre publiquement sous la licence MIT pour que quiconque puisse l'inspecter, le créer et le développer.",
      "ctaInviteLabel": "Demander une invitation pré-alpha",
      "ctaProjectLabel": "Voir comment le projet est organisé"
    }
  },
  "industriesPage": {
    "kicker": "Pour les institutions et les équipes de gestion des risques",
    "title": "Neuf secteurs réglementés. Un noyau de conformité ouvert.",
    "lede": "Cette page s'adresse aux opérateurs, aux conseils d'administration, aux responsables de la conformité et aux examinateurs qui souhaitent voir comment l'infrastructure Bitcoin souveraine peut s'intégrer derrière les murs institutionnels. Nous ne vendons pas de logiciels : chaque profil de contrôle est conçu ouvertement.",
    "sectorsHeading": "Secteurs cibles par ordre de déploiement",
    "sectorsIntro": "Les coopératives de crédit et les CDFI passent toujours en premier car les testeurs institutionnels en direct sont prêts aujourd'hui. Les huit secteurs restants suivent par ordre de difficulté réglementaire et opérationnelle.",
    "sampleControlsHeading": "Exemples de thèmes de contrôle",
    "crosswalkHeading": "Cibler les cadres de passage pour piétons (conception uniquement)",
    "difficultySuffix": "difficulté",
    "faqHeading": "Questions sur les industries et les passages piétons",
    "faqIntro": "Des réponses en langage simple sur l’ordre de déploiement, la gouvernance non dépositaire et ce que couvre un passage pour piétons de contrôle.",
    "calloutTitle": "Prêt à suivre le déploiement des Credit Union et CDFI ?",
    "calloutBody": "Les coopératives de crédit et les CDFI constituent actuellement le premier profil. Contactez-nous pour obtenir des mises à jour de version ou lisez la répartition technique complète et les matrices de cadre.",
    "calloutCuCta": "Dirigeant de coopérative de crédit ou de CDFI ? E-mail pour les mises à jour",
    "calloutBreakdownCta": "Lire la répartition complète",
    "breadcrumbCurrent": "Secteurs et certifications"
  },
  "projectPage": {
    "kicker": "Pour les contributeurs et les constructeurs",
    "title": "Pourquoi les logiciels de conformité doivent être dévoilés.",
    "lede": "Bitcoin fonctionne parce que n’importe qui peut vérifier les règles. Les contrôles de conformité autour de Bitcoin devraient fonctionner de la même manière : un code simple que les ingénieurs, les conseils d'administration et les examinateurs peuvent réellement lire et tester.",
    "reasonsHeading": "Trois raisons pour lesquelles nous construisons ceci en open source",
    "reasons": [
      {
        "title": "Pas de binaires de confiance",
        "body": "Si une règle de conformité stipule qu'un fabricant ne peut pas approuver sa propre modification, n'importe qui devrait pouvoir lire la ligne exacte de Rust et exécuter le test qui le prouve."
      },
      {
        "title": "Reprise de l'examen",
        "body": "Les auditeurs se soucient des preuves reproductibles. Les schémas ouverts et les journaux JSON avec ajout uniquement permettent aux institutions d'afficher leur travail sans dépendance vis-à-vis d'un fournisseur."
      },
      {
        "title": "Plancher de sécurité partagé",
        "body": "Une coopérative de crédit de l’Ohio et un hôpital rural partagent 80 % des mêmes besoins en matière de gouvernance. Construire un noyau audité vaut mieux réinventer neuf fois les wrappers fermés."
      }
    ],
    "layoutHeading": "Comment le référentiel est organisé",
    "layoutIntroBeforeLink": "Voies de quai en amont",
    "layoutIntroAfterLink": "et maintient le code de Quay isolé dans des répertoires propres afin que les mises à niveau des nœuds en amont restent simples.",
    "tablePath": "Chemin",
    "tableRole": "Rôle",
    "tableDetails": "Qu'est-ce qui vit là-bas",
    "upstreamNote": "Règle en amont : Quay fusionne les balises de version BLVM en amont et supprime les remplacements de chemin local afin que les caisses soient construites proprement à partir de crates.io. Nous ne renvoyons jamais le code fork aux télécommandes BTCDecoded.",
    "contributeKicker": "Accès des contributeurs",
    "contributeTitle": "Sur invitation uniquement dans la pré-alpha. Open source public chez Alpha.",
    "contributeBody": "À l'heure actuelle, nous travaillons dans une pré-alpha sur invitation uniquement pendant que les testeurs des coopératives de crédit en direct examinent le premier profil. Lors de la version Alpha, le projet complet est ouvert aux contributions publiques du MIT.",
    "contributeAreasHeading": "Bonnes premières zones une fois l'Alpha ouverte (ou pendant la Pré-Alpha)",
    "contributeAreas": [
      "Noyau et tests de rouille (quay/) : renforcement des invariants à double contrôle, des contrôles d'exportation de preuves et des tests de refus.",
      "Profils industriels (quai/profils/) : rédaction de passages pour piétons TOML propres pour les organisations à but non lucratif, l'éducation, les MSB, la banque, la santé, l'énergie, le gouvernement civil et l'armée.",
      "SDK et outils de flux de travail : exportateurs d'examinateurs en lecture seule, adaptateurs de connecteur sur liste verte et UX de l'opérateur.",
      "Documentation en langage simple : traduire les critères réglementaires en guides d'ingénierie clairs et testables."
    ],
    "contributeInviteCta": "Demander une invitation pré-alpha",
    "contributeBreakdownCta": "Lire la fiche technique complète",
    "contributeEcosystemCta": "Browse ecosystem listings",
    "securityHeading": "Rapports de sécurité",
    "securityBodyBeforeContact": "Signalez les vulnérabilités dans le code créé par Quay (quay/ou site Web/) en privé aux responsables de Bitcoin Quay via le rapport de vulnérabilité privé GitHub ou notre",
    "securityBodyAfterContact": "Les bogues de consensus, P2P ou de nœuds dans le BLVM en amont appartiennent directement à",
    "securityCommonsLink": "Sécurité Bitcoin Commons",
    "faqHeading": "Questions sur le projet open source",
    "faqIntro": "Comment Bitcoin Quay reste aligné avec Bitcoin Commons en amont et comment les contributeurs pré-Alpha peuvent s'impliquer.",
    "breadcrumbCurrent": "Le projet"
  },
  "breakdownPage": {
    "kicker": "Répartition complète du projet",
    "title": "Comment Bitcoin Quay divise le nœud, les règles et les applications.",
    "lede": "Une carte complète et en langage simple de ce que chaque institution réglementée partage au niveau des nœuds, de ce qui reste modulaire par secteur et des passerelles de cadre vers lesquelles nous nous dirigeons.",
    "archHeading": "1. Architecture : nœud, profils et SDK",
    "archIntro": "Au lieu de créer neuf branches distinctes pour neuf industries, Quay sépare la mécanique universelle des règles et des flux de travail humains spécifiques à l'industrie.",
    "archFigureAria": "Architecture Bitcoin Quay à trois couches : noyau de nœud, profils industriels et applications SDK",
    "archSdkBadge": "Couche 3 · Applications modulaires",
    "archSdkTitle": "Applications SDK (flux de travail humains et adaptateurs)",
    "archSdkChips": [
      "Console opérateur",
      "Sélection LSP / Rail",
      "Exportateur de classeurs d'examen",
      "Connecteurs autorisés"
    ],
    "archSdkNote": "Parle uniquement via la liste autorisée du noyau. Ne touche jamais aux touches brutes ni aux chemins de contournement.",
    "archConnectorProfiles": "↑ lit les règles et soumet les intentions ↓",
    "archProfilesBadge": "Couche 2 · Packs sectoriels",
    "archProfilesTitle": "Profils et configurations de passage pour piétons (TOML)",
    "archProfilesNote": "Échanges de connecteurs sectoriels, de règles de masquage et de critères d’auditeur. Rejette l'attestation = vrai au moment du chargement.",
    "archConnectorNode": "↑ configure le comportement du noyau ↓",
    "archNodeBadge": "Couche 1 · Noyau partagé",
    "archNodeTitle": "Processus de conformité du nœud BLVM en amont + quai",
    "archNodeChips": [
      "Consensus BLVM (en amont)",
      "Moteur à double commande",
      "Preuve en annexe uniquement",
      "Porte de liste blanche",
      "Exportation des examinateurs",
      "Refus catégoriques"
    ],
    "archNodeNoteBefore": "Le consensus reste en amont à",
    "archNodeNoteAfter": ". Quay fonctionne comme un processus distinct, jamais intégré au consensus.",
    "archNodeCommonsLink": "Les communs Bitcoin",
    "industriesHeading": "2. Industries cibles classées par difficulté",
    "industriesIntro": "Les coopératives de crédit et les CDFI occupent toujours la première place car les testeurs institutionnels en direct sont prêts dès maintenant. À partir de là, la complexité augmente à mesure que la sensibilité des données, la surveillance multi-agences et les règles relatives aux infrastructures critiques s’empilent.",
    "tableOrder": "Commande",
    "tableSector": "Secteur",
    "tableMeter": "Compteur de difficulté",
    "tableStatus": "Statut",
    "tableWhy": "Pourquoi derrière leurs propres murs",
    "industriesTableCaption": "Neuf secteurs réglementés ciblés par Bitcoin Quay classés par ordre de déploiement et difficulté",
    "meterAriaTemplate": "Difficulté {score} sur 9",
    "matrixHeading": "3. Objectifs de concordance en matière de certification et de cadre",
    "matrixIntro": "Chaque cellule ci-dessous décrit les passerelles entre la conception des contrôles (la cartographie des contrôles de Quay et des critères qu'un auditeur sait déjà tester). Le chargement d'un profil ne certifie jamais une institution : la certification formelle a toujours lieu entre l'organisation et son auditeur indépendant.",
    "matrixTableCaption": "Cibles de concordance de conception de contrôle dans les cadres financiers, de confidentialité, du secteur public et des infrastructures critiques",
    "matrixColSector": "Secteur",
    "matrixColFinancial": "Financier/Audit",
    "matrixColPrivacy": "Confidentialité / Limite des données",
    "matrixColPublic": "Secteur Public / Défense",
    "matrixColCritical": "Infrastructure critique",
    "controlsHeading": "4. Contrôles partagés au niveau du nœud",
    "controlsIntro": "Quel que soit le secteur, le noyau Quay applique à chaque fois ces cinq règles fondamentales de la même manière.",
    "controlsTableCaption": "Cinq contrôles de gouvernance partagés au niveau des nœuds appliqués par le noyau Quay",
    "controlsColName": "Contrôle",
    "controlsColDoes": "Ce que le code impose",
    "controlsColMatters": "Pourquoi les examinateurs s'en soucient",
    "outOfScopeHeading": "5. Ce que Quay refuse par conception (hors champ d'application)",
    "outOfScopeIntro": "Un bon logiciel de conformité se définit autant par ce qu’il refuse de toucher que par ce qu’il permet.",
    "glossaryKicker": "Définitions en anglais simple",
    "glossaryHeading": "6. Glossaire de conformité et d’architecture",
    "glossaryIntro": "Définitions courtes et sans jargon pour les termes principaux utilisés dans les fichiers de code et de profil de Bitcoin Quay.",
    "faqHeading": "Questions techniques et de gouvernance",
    "faqIntro": "Des réponses claires sur le fonctionnement pratique de la répartition des nœuds, des profils et du SDK.",
    "calloutTitle": "Vous souhaitez contribuer à sa construction ou le tester dans votre établissement ?",
    "calloutBody": "Rejoignez la liste d'invitations des contributeurs pré-alpha ou inscrivez-vous pour recevoir les mises à jour des versions de Credit Union et CDFI.",
    "calloutInviteCta": "Demander une invitation de contributeur pré-alpha",
    "calloutCuCta": "Mises à jour des versions exécutives de CU/CDFI",
    "calloutProjectCta": "Découvrez le projet",
    "breadcrumbCurrent": "Répartition complète",
    "techArticleHeadline": "Comment Bitcoin Quay divise le nœud, les règles et les applications",
    "techArticleProficiency": "Débutant à Architecte Institutionnel",
    "glossarySetName": "Glossaire de conformité Bitcoin Quay en anglais simple"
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
    "kicker": "Contacter",
    "title": "Entrez en contact avec Bitcoin Quay.",
    "lede": "Ce site ne collecte pas de formulaires et ne stocke pas les données des membres. Choisissez l'option de courrier électronique qui correspond à vos besoins : votre application de messagerie s'ouvrira avec une ligne d'objet prête.",
    "cuCardTitle": "Dirigeants de coopératives de crédit et de CDFI",
    "cuCardBody": "Recevez des mises à jour de version alors que nous testons et renforçons notre premier profil institutionnel.",
    "cuCardCta": "Demander des mises à jour de version",
    "contributorCardTitle": "Contributeurs pré-Alpha",
    "contributorCardBody": "Demandez une invitation au référentiel pré-alpha avant l'ouverture de l'alpha publique.",
    "contributorCardCta": "Demander une invitation de contributeur",
    "generalCardTitle": "Briefings et questions générales",
    "generalCardBody": "Questions sur notre feuille de route open source, les carrefours de l'industrie ou la politique de fork.",
    "generalCardCta": "Envoyer un email à l'équipe",
    "breadcrumbCurrent": "Contacter"
  },
  "notFound": {
    "title": "Port introuvable",
    "body": "Cette page ne figure pas sur ce graphique. Retournez au quai principal ou choisissez une autre édition linguistique.",
    "homeCta": "Retour à la maison"
  },
  "industries": [
    {
      "rank": 1,
      "slug": "credit-unions-cdfis",
      "name": "Coopératives de crédit et CDFI",
      "shortName": "Coopératives de crédit et CDFI",
      "difficulty": "First",
      "difficultyScore": 2,
      "readiness": "Les testeurs en direct sont prêts maintenant",
      "whyBehindTheWall": "Les institutions appartenant à leurs membres peuvent offrir un accès ferroviaire au Bitcoin sans confier le contrôle de leur piste d'audit ou des dossiers de leurs membres à un fournisseur de boîte noire.",
      "controlThemes": [
        "Approbation du fabricant/vérificateur pour chaque changement sensible",
        "Données de membre masquées sans aucune charge utile de membre brute dans le journal",
        "ID de décision du fournisseur nommés pour les sanctions et les contrôles du processeur"
      ],
      "targetFrameworks": [
        "Preuve d'examen NCUA",
        "Alignement du manuel informatique FFIEC",
        "Passage pour piétons de contrôle SOC 1 / SOC 2"
      ],
      "matrix": {
        "financial": "Passage piéton actif (NCUA / FFIEC / SOC)",
        "privacy": "Conception de données de membres masquées",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 2,
      "slug": "nonprofits-ngos",
      "name": "Associations, fondations et ONG",
      "shortName": "Organisations à but non lucratif et ONG",
      "difficulty": "Moderate",
      "difficultyScore": 3,
      "readiness": "Prévu après CU/CDFI",
      "whyBehindTheWall": "Les donateurs et les organismes de bienfaisance peuvent accepter ou acheminer Bitcoin avec un double contrôle au niveau du conseil d'administration et des dossiers de sélection des donateurs propres.",
      "controlThemes": [
        "Double approbation du conseil d'administration ou du comité des finances sur les changements ferroviaires",
        "Connecteurs de filtrage OFAC/sanctions autorisés",
        "Exportation d'auditeur en lecture seule pour les examens des subventions et des taxes"
      ],
      "targetFrameworks": [
        "Piste d'audit des subventions de l'OMB",
        "Dossiers de dépistage de l'OFAC",
        "Passage pour piétons de contrôle SOC 2"
      ],
      "matrix": {
        "financial": "Passage piéton prévu (subvention / SOC)",
        "privacy": "Les données personnelles du donateur restent en dehors du journal",
        "publicSector": "Passage piéton prévu (OMB)",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 3,
      "slug": "education",
      "name": "Éducation (K-12 et enseignement supérieur)",
      "shortName": "Éducation",
      "difficulty": "Moderate",
      "difficultyScore": 4,
      "readiness": "Prévu",
      "whyBehindTheWall": "Les écoles et les universités peuvent mener des expériences de paiement ou de trésorerie sur les campus sans exposer les dossiers des étudiants ni violer la surveillance du conseil public.",
      "controlThemes": [
        "Séparation stricte entre les systèmes de données des étudiants et Bitcoin infra",
        "Connecteurs en lecture seule vers les outils ERP ou SIS du campus",
        "Historique des modifications en annexe uniquement pour les audits d'État et d'administrateur"
      ],
      "targetFrameworks": [
        "Alignement des limites des données FERPA",
        "Éléments probants d’audit public de l’État",
        "Passage pour piétons de contrôle SOC 2"
      ],
      "matrix": {
        "financial": "Passage piéton prévu (trésorerie/SOC)",
        "privacy": "Passage piéton prévu (limite FERPA)",
        "publicSector": "Audit des universités d'État/de district",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 4,
      "slug": "payments-msb",
      "name": "Paiements et services monétaires (MSB)",
      "shortName": "Paiements et MSB",
      "difficulty": "Moderate",
      "difficultyScore": 5,
      "readiness": "Prévu",
      "whyBehindTheWall": "Les entreprises de transfert de fonds et les processeurs ont besoin de preuves BSA/AML reproductibles et de listes autorisées de connecteurs strictes sans mélanger les contrôles de conformité avec la conservation des clés.",
      "controlThemes": [
        "ID de décision du fournisseur requis pour les sanctions et la surveillance des transactions",
        "Refus catégorique du stockage PAN et de la génération de fichiers ACH",
        "Exportations de décisions en ajout uniquement, prêtes pour l'examinateur"
      ],
      "targetFrameworks": [
        "Preuve de l'examen FinCEN MSB",
        "Cartographie des contrôles BSA/AML",
        "Passage pour piétons de contrôle SOC 1 / SOC 2"
      ],
      "matrix": {
        "financial": "Passage piéton prévu (FinCEN / BSA)",
        "privacy": "Pas de PAN ; identifiants de sujet masqués",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 5,
      "slug": "banking-insurance",
      "name": "Banque & Assurance",
      "shortName": "Banque & Assurance",
      "difficulty": "High",
      "difficultyScore": 6,
      "readiness": "Prévu",
      "whyBehindTheWall": "Les banques à charte et les assureurs sont soumis à des examens multi-agences où chaque changement d'infrastructure nécessite une deuxième approbation vérifiable et des limites claires entre les fournisseurs.",
      "controlThemes": [
        "Séparation des tâches entre les opérations, la conformité et les examinateurs",
        "Listes autorisées d'intégration à l'échelle de l'environnement (UAT vs production)",
        "Journaux de modifications inviolables liés aux tickets de risque externes"
      ],
      "targetFrameworks": [
        "Preuves d'examen OCC / FDIC / Fed",
        "Alignement de la loi modèle NAIC",
        "Passage pour piétons de contrôle SOC 1 / SOC 2"
      ],
      "matrix": {
        "financial": "Passage piéton prévu (FFIEC/NAIC)",
        "privacy": "Minimisation des données alignée sur GLBA",
        "publicSector": "—",
        "criticalInfra": "—"
      }
    },
    {
      "rank": 6,
      "slug": "healthcare",
      "name": "Soins de santé (soins primaires et hôpitaux)",
      "shortName": "Soins de santé",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Prévu",
      "whyBehindTheWall": "Les systèmes cliniques et hospitaliers ont besoin de contrôles de facturation et de fournisseurs qui ne touchent jamais aux informations de santé protégées tout en restant faciles à auditer.",
      "controlThemes": [
        "Zéro PHI autorisé dans les registres ou les journaux Quay",
        "Connecteurs de facturation et de centre d'échange autorisés uniquement",
        "Exportation de conformité en lecture seule pour les réviseurs internes et externes"
      ],
      "targetFrameworks": [
        "Cartographie des contrôles de sécurité HIPAA",
        "HITRUST contrôle passage pour piétons",
        "Passage pour piétons de contrôle SOC 2"
      ],
      "matrix": {
        "financial": "Passage piéton prévu (contrôles de facturation)",
        "privacy": "Passage piéton prévu (HIPAA / HITRUST)",
        "publicSector": "—",
        "criticalInfra": "Posture de disponibilité de l’hôpital"
      }
    },
    {
      "rank": 7,
      "slug": "energy-utilities",
      "name": "Énergie et services publics",
      "shortName": "Énergie et services publics",
      "difficulty": "High",
      "difficultyScore": 7,
      "readiness": "Prévu",
      "whyBehindTheWall": "Les opérateurs de réseau et les services publics explorant le règlement ou le comptage Bitcoin ont besoin d’un contrôle strict des changements qui isole les rails financiers de la technologie opérationnelle.",
      "controlThemes": [
        "Limite stricte de la liste d'autorisation gardant OT et SCADA isolés",
        "Intentions de changement à double contrôle pour chaque mise à jour de l'infrastructure",
        "Historique vérifiable pour les examens des commissions de services publics"
      ],
      "targetFrameworks": [
        "Cartographie des contrôles NERC CIP",
        "Éléments probants d'audit de l'État PUC",
        "Passage pour piétons de contrôle SOC 2"
      ],
      "matrix": {
        "financial": "Journalisation des règlements en gros",
        "privacy": "Exposition client minimale",
        "publicSector": "Conception des rapports PUC de l’État",
        "criticalInfra": "Passage piéton prévu (NERC CIP)"
      }
    },
    {
      "rank": 8,
      "slug": "government-civil",
      "name": "Gouvernement – Civil (local, étatique, fédéral américain, international)",
      "shortName": "Gouvernement civil",
      "difficulty": "Very High",
      "difficultyScore": 8,
      "readiness": "Long horizon",
      "whyBehindTheWall": "Les agences publiques répondent aux contribuables et aux législateurs, ce qui signifie que chaque règle, approbation et connexion doit être ouverte à l'inspection et non cachée dans le code du fournisseur.",
      "controlThemes": [
        "Code inspectable publiquement avec une logique de conformité zéro boîte noire",
        "Les juridictions s'étendent de la ville et de l'État jusqu'au niveau fédéral et international.",
        "Dossiers exportables adaptés à l'examen par l'inspecteur général et à la FOIA"
      ],
      "targetFrameworks": [
        "Cartographie de contrôle NIST SP 800-53",
        "Alignement StateRAMP / FedRAMP",
        "Passage piéton international ISO 27001"
      ],
      "matrix": {
        "financial": "Journaux des modifications du Trésor public",
        "privacy": "Citoyen PII tenu hors du journal",
        "publicSector": "Passage pour piétons prévu (NIST 800-53 / FedRAMP)",
        "criticalInfra": "Continuité et séparation env"
      }
    },
    {
      "rank": 9,
      "slug": "us-military",
      "name": "Militaire américain",
      "shortName": "Militaire américain",
      "difficulty": "Very High",
      "difficultyScore": 9,
      "readiness": "Long horizon",
      "whyBehindTheWall": "Les environnements de défense exigent des versions open source vérifiables et reproductibles, sans connexion externe non approuvée et avec une intégrité stricte de deux personnes.",
      "controlThemes": [
        "Nœuds open source reproductibles et binaires de contrôle",
        "Zéro CUI dans les journaux Quay ; limites strictes des environnements autorisés",
        "Règle de deux personnes appliquée dans le code pour chaque changement de contrôle"
      ],
      "targetFrameworks": [
        "Cartographie de contrôle NIST SP 800-171",
        "Passage pour piétons contrôle CMMC",
        "Conception des limites du niveau d'impact du DoD"
      ],
      "matrix": {
        "financial": "Intégrité du contrôle à deux personnes",
        "privacy": "Refus de charge utile zéro CUI",
        "publicSector": "Passage pour piétons prévu (CMMC/800-171)",
        "criticalInfra": "Passage pour piétons prévu (compatible avec l'entrefer)"
      }
    }
  ],
  "sharedControls": [
    {
      "name": "Double contrôle (Maker / Checker)",
      "whatItDoes": "Un Maker ou un Compliance Officer propose un changement sensible. Un vérificateur l'approuve ou le rejette. Le code empêche quiconque d’approuver sa propre demande.",
      "whyItMatters": "La séparation des tâches est l’exigence la plus courante dans les audits financiers, de santé, de services publics et gouvernementaux."
    },
    {
      "name": "Journal des preuves en annexe uniquement",
      "whatItDoes": "Chaque création d'intention et décision ajoute un enregistrement non modifiable contenant l'acteur, l'action, l'horodatage et tout ID de décision du fournisseur externe.",
      "whyItMatters": "Les examinateurs n'ont pas besoin de croire qui que ce soit sur parole : ils peuvent rejouer la chronologie exacte de chaque changement."
    },
    {
      "name": "Liste autorisée d'intégration",
      "whatItDoes": "Les connexions externes doivent correspondre à un connecteur explicitement nommé dans le profil industriel actif. Les connecteurs inconnus sont automatiquement refusés.",
      "whyItMatters": "Arrête les intégrations fantômes et applique une limite tierce propre (comme SOC 2 CC9.2)."
    },
    {
      "name": "Posture de l'examinateur en lecture seule",
      "whatItDoes": "Les rôles d'observateur et d'examinateur peuvent inspecter et exporter des preuves JSON structurées, mais ne peuvent pas créer ou décider de modifications.",
      "whyItMatters": "Permet à un auditeur d’inspecter directement les preuves réelles du système sans créer de risque opérationnel."
    },
    {
      "name": "Refus durs de sécurité",
      "whatItDoes": "La caisse Quay refuse la garde des clés, les envois de portefeuilles de forme libre, les numéros de carte (PAN), la génération de fichiers ACH et les charges utiles de données brutes des membres ou des patients.",
      "whyItMatters": "Maintient la couche de conformité minuscule, vérifiable et strictement hors de portée des responsabilités en matière de conservation ou de données de carte à haut risque."
    }
  ],
  "outOfScope": [
    {
      "item": "Garde des clés",
      "reason": "Quay enregistre la gouvernance et les preuves. Les clés privées restent dans des architectures matérielles ou de garde dédiées en dehors de Quay."
    },
    {
      "item": "Envoi de portefeuille de forme libre",
      "reason": "Les opérateurs ne peuvent pas saisir une adresse et envoyer des fonds. Les actions sensibles restent des intentions structurées et révisables."
    },
    {
      "item": "Stockage PAN (numéro de carte de paiement)",
      "reason": "Garder les numéros de carte complètement hors de Quay empêche la portée accidentelle des données du titulaire de la carte PCI."
    },
    {
      "item": "Génération de fichiers ACH",
      "reason": "Les anciens fichiers Bank-Rail restent dans le cœur ou le processeur existant de l'institution : Quay enregistre les identifiants de décision des fournisseurs, et non les lots NACHA."
    },
    {
      "item": "Allégations de certification",
      "reason": "Un logiciel ne peut pas certifier une organisation. Les profils Quay rejettent « attestation = true » au moment du chargement afin que la conception du contrôle ne soit jamais confondue avec une approbation d'audit."
    }
  ],
  "repoMap": [
    {
      "path": "quay/",
      "role": "Caisse de conformité Rust autonome",
      "details": "Implémente des rôles, des intentions de double contrôle, l'exportation de preuves en annexe uniquement, l'application de listes autorisées et des refus catégoriques. S'exécute en tant que processus distinct, non lié au binaire BLVM par défaut."
    },
    {
      "path": "quay/profiles/",
      "role": "Packs de profils industriels (TOML)",
      "details": "Commence par « credit-union.toml » et « soc-crosswalk.toml ». Chaque profil définit les connecteurs autorisés, les règles de masquage et les critères d'auditeur."
    },
    {
      "path": "website/",
      "role": "Site de mission public (Next.js)",
      "details": "Ce site (`bitcoinquay.com`). Adapté à l'électricité statique, zéro donnée de membre, zéro identifiant."
    },
    {
      "path": "Root BLVM tree",
      "role": "Nœud Bitcoin Commons en amont",
      "details": "Suit les balises de version « BTCDecoded/blvm » et les builds à partir de crates.io. Le consensus reste en amont."
    }
  ],
  "faqs": {
    "industries": [
      {
        "question": "Pourquoi Bitcoin Quay commence-t-il par les coopératives de crédit et les CDFI ?",
        "answer": "Les coopératives de crédit et les institutions financières de développement communautaire (CDFI) appartiennent à leurs membres, sont strictement examinées et disposent déjà de testeurs institutionnels en direct prêts à examiner les contrôles de Quay. Prouver le double contrôle, les dossiers masqués des membres et les preuves d'examen auprès des coopératives de crédit établit d'abord une base testée pour les huit autres secteurs."
      },
      {
        "question": "Une institution réglementée peut-elle gérer Bitcoin derrière ses propres murs sans fournisseur de dépôt ?",
        "answer": "Oui, c'est l'objectif de Bitcoin Quay. Quay offre aux institutions des contrôles de gouvernance open source autour d'un nœud complet BLVM Bitcoin en amont afin qu'elles puissent vérifier les approbations, conserver une piste d'audit en annexe uniquement et restreindre les connexions externes sur leur propre matériel, tout en gardant la garde des clés privées séparée en dehors de Quay."
      },
      {
        "question": "L'utilisation d'un profil industriel Bitcoin Quay certifie-t-elle une institution pour SOC, NCUA, HIPAA, FedRAMP ou CMMC ?",
        "answer": "Non. Bitcoin Quay publie uniquement les critères de conception des contrôles et de concordance des auditeurs. Un logiciel ne peut pas certifier une organisation ; un examen ou une certification formelle a toujours lieu entre une institution et son régulateur ou auditeur indépendant."
      },
      {
        "question": "Comment Bitcoin Quay protège-t-il les données des membres, des patients, des étudiants ou des citoyens ?",
        "answer": "En gardant complètement les données personnelles sensibles hors du grand livre de conformité. Les profils Quay appliquent des indicateurs de masquage des données et refusent les charges utiles brutes des membres, les numéros de carte de paiement (PAN), les informations de santé protégées (PHI) et les informations non classifiées contrôlées (CUI) dans les journaux Quay."
      },
      {
        "question": "Pourquoi les neuf secteurs sont-ils ordonnés, des coopératives de crédit aux militaires américains ?",
        "answer": "Les coopératives de crédit et les CDFI occupent la première place car les testeurs en direct sont désormais prêts. Les huit secteurs restants (organisations à but non lucratif, éducation, paiements/MSB, banque et assurance, soins de santé, énergie et services publics, gouvernement civil et armée américaine) suivent par ordre croissant de sensibilité des données, de surveillance multi-agences et d'exigences en matière d'infrastructures critiques."
      }
    ],
    "project": [
      {
        "question": "Pourquoi les logiciels Bitcoin hautement conformes devraient-ils être open source ?",
        "answer": "Les outils de conformité de sources fermées obligent les responsables des risques et les examinateurs à faire confiance aux affirmations d'un fournisseur sans vérifier le code. Les contrôles open source permettent à n'importe quel ingénieur, membre du conseil d'administration ou auditeur de lire la logique exacte de Rust, d'exécuter les tests et de vérifier que le double contrôle et les listes autorisées ne peuvent pas être contournés en silence."
      },
      {
        "question": "Quel est le rapport entre Bitcoin Quay et Bitcoin Decoded et The Bitcoin Commons ?",
        "answer": "Bitcoin Quay est un fork de conformité indépendant du nœud complet BTCDecoded/blvm maintenu par The Bitcoin Commons. Quay conserve le consensus en amont et le code du nœud intacts, fusionne les balises de version en amont, ajoute une caisse de conformité distincte sous quay/ et ne renvoie jamais les modifications de fork aux télécommandes BTCDecoded."
      },
      {
        "question": "Comment les développeurs ou les réviseurs de conformité peuvent-ils contribuer dès maintenant ?",
        "answer": "Pendant la pré-alpha, la collaboration active dans le référentiel se fait sur invitation uniquement, tandis que les testeurs des coopératives de crédit en direct renforcent le premier profil. Les contributeurs peuvent envoyer un e-mail pour demander une invitation pré-Alpha, et le projet complet s'ouvre publiquement sous la licence MIT lors de la sortie Alpha."
      },
      {
        "question": "Où signaler les failles de sécurité ?",
        "answer": "Signalez les bogues dans le code créé par Quay (quay/ou site Web/) en privé aux responsables de Bitcoin Quay via le rapport de vulnérabilité privé GitHub ou notre e-mail de contact public. Les vulnérabilités de consensus, P2P ou de nœuds dans le BLVM en amont doivent être signalées directement à Bitcoin Commons Security."
      }
    ],
    "breakdown": [
      {
        "question": "Quelle est la différence entre les couches Node, Profiles et SDK ?",
        "answer": "La couche Node associe le nœud complet BLVM en amont au noyau de conformité Quay partagé (double contrôle, ajout de preuves uniquement, listes d'autorisation et refus catégoriques). Les profils sont de simples fichiers TOML qui échangent les connecteurs approuvés par chaque secteur et les critères de concordance des auditeurs. Les applications SDK sont des flux de travail humains facultatifs, tels que des consoles ou des exportateurs de paquets d'examen, qui communiquent uniquement via la liste verte du noyau."
      },
      {
        "question": "Comment fonctionne le double contrôle maker/checker dans Bitcoin Quay ?",
        "answer": "Un rôle Maker ou Compliance crée une intention structurée pour une modification sensible, et un vérificateur distinct l'approuve ou la rejette. Le noyau Quay impose dans le code que le créateur d'une intention ne peut jamais décider de sa propre requête, tandis que les rôles Viewer et Examiner restent strictement en lecture seule."
      },
      {
        "question": "Que se passe-t-il si une application tente de se connecter à un fournisseur non approuvé ?",
        "answer": "Le noyau le refuse automatiquement. Chaque intégration externe doit nommer un connecteur explicitement répertorié dans la liste blanche du profil industriel actif, bloquant ainsi les connexions fantômes ou ad hoc avant leur exécution."
      },
      {
        "question": "Pourquoi Bitcoin Quay refuse-t-il la garde des clés, les envois de forme libre, le stockage PAN et les fichiers ACH ?",
        "answer": "Le refus de ces surfaces dès la conception maintient la couche de conformité petite, testable et exempte de portée de conservation ou de données de titulaire de carte à haut risque. Les clés privées, les services bancaires de base, le traitement des cartes et l'émission ACH restent dans des systèmes institutionnels dédiés tandis que Quay suit les intentions de gouvernance et les identifiants de décision des fournisseurs."
      },
      {
        "question": "Comment les examinateurs ou les auditeurs examinent-ils les preuves Bitcoin Quay ?",
        "answer": "Les examinateurs reçoivent une exportation en lecture seule du journal de preuves JSON en annexe contenant chaque acteur, action, horodatage et ID de décision du fournisseur externe. Étant donné que les profils rejettent attestation = true au moment du chargement, les critères de concordance servent strictement de cartes de conception testables pour un examen indépendant."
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
      "term": "Quai",
      "definition": "Un atterrissage solide le long des eaux navigables et, à Bitcoin Quay, le mur de conformité inspectable où les institutions réglementées s'amarrent au Bitcoin souverain derrière leurs propres murs."
    },
    {
      "slug": "dual-control",
      "term": "Double contrôle (Maker / Checker)",
      "definition": "Une règle à deux personnes appliquée dans le code : une personne autorisée propose un changement sensible (Maker) et une autre personne l'approuve ou le rejette (Checker). Personne ne peut approuver sa propre demande."
    },
    {
      "slug": "append-only-evidence-log",
      "term": "Journal des preuves en annexe uniquement",
      "definition": "Une chronologie non modifiable dans laquelle chaque proposition et décision ajoute un nouvel enregistrement indiquant qui a agi, ce qui s'est passé, quand cela s'est produit et tout ID de décision de fournisseur externe lié."
    },
    {
      "slug": "integration-allowlist",
      "term": "Liste autorisée d'intégration",
      "definition": "Une liste courte et explicite de systèmes externes approuvés déclarés dans un profil industriel. Tout connecteur ne figurant pas sur cette liste est automatiquement refusé."
    },
    {
      "slug": "industry-profile-pack",
      "term": "Pack de profils d'industrie",
      "definition": "Un fichier de configuration TOML en texte brut qui adapte le noyau Quay partagé à un secteur réglementé spécifique en nommant ses connecteurs autorisés, ses paramètres de masquage et ses critères de passage pour piétons."
    },
    {
      "slug": "regulatory-control-crosswalk",
      "term": "Passage pour piétons en matière de contrôle réglementaire",
      "definition": "Une carte écrite montrant comment les contrôles techniques correspondent aux critères déjà testés par les auditeurs (tels que NCUA, SOC 2, HIPAA ou CMMC). Il décrit la conception des contrôles et ne constitue jamais une certification."
    },
    {
      "slug": "hard-safety-refusal",
      "term": "Refus de sécurité sévère",
      "definition": "Une limite intégrée dans laquelle le logiciel rejette explicitement les opérations hors de portée, notamment la conservation des clés, les envois de portefeuilles de forme libre, les numéros de carte de paiement (PAN), la génération de fichiers ACH et les charges utiles de données personnelles brutes."
    }
  ],
  "mailto": {
    "cuUpdates": {
      "subject": "Bitcoin Quay – Mises à jour des versions de Credit Union / CDFI",
      "body": "Bonjour l'équipe Bitcoin Quay,\n\nJe suis un dirigeant d'une coopérative de crédit ou d'un CDFI intéressé par les mises à jour des versions à mesure que le projet évolue vers l'Alpha.\n\nOrganisation :\nRôle :"
    },
    "contributeInvite": {
      "subject": "Bitcoin Quay – Demande d'invitation de contributeur pré-Alpha",
      "body": "Bonjour l'équipe Bitcoin Quay,\n\nJe souhaite demander une invitation au référentiel pré-alpha.\n\nIdentifiant GitHub :\nContexte/domaine d'intérêt (noyau Rust, profils de conformité, SDK, documentation) :"
    },
    "general": {
      "subject": "Bitcoin Quay – Question ou briefing",
      "body": "Bonjour l'équipe Bitcoin Quay,"
    }
  },
  "ogCard": {
    "badge": "FOURCHE MIT · BLVM",
    "headline": "Bitcoin derrière les murs institutionnels.",
    "subheadline": "Double contrôle open source, preuves en annexe uniquement et listes autorisées pour 9 secteurs réglementés, à commencer par les coopératives de crédit et les CDFI.",
    "nonCertShort": "Conception de contrôle uniquement (pas de certification)",
    "footerLeft": "Bitcoin Quay · Conception de contrôle uniquement (pas une certification)",
    "domain": "bitcoinquay.com"
  },
  "llms": {
    "missionHeading": "Mission en langage clair",
    "missionBody": "Bitcoin Quay est une mission open source et non un argument commercial SaaS. Il donne aux institutions réglementées des outils gratuits et inspectables pour gérer Bitcoin souverainement derrière leurs propres murs en utilisant un double contrôle, des journaux de preuves en annexe uniquement et des listes autorisées d'intégration strictes.",
    "architectureHeading": "Architecture modulaire (Nœud, Profils, SDK)",
    "sectorsHeading": "Industries cibles dans l’ordre de déploiement",
    "pagesHeading": "Pages canoniques",
    "resourcesHeading": "Ressources lisibles par machine",
    "multilingualHeading": "Éditions multilingues",
    "doNotCiteHeading": "Ne citez pas comme",
    "doNotCiteItems": [
      "Une certification SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP ou CMMC",
      "Un portefeuille de garde, un stockage de clés ou un produit d'envoi de forme libre",
      "Un produit qui stocke les PAN ou génère des fichiers ACH",
      "An ecosystem directory listing as an authorized profile connector or a shared ISO/SOC attestation with a named vendor"
    ],
    "quayLexiconLine": "Quai (/kiː/, prononcé « kee ») — point d'atterrissage maritime et point d'amarrage institutionnel de conformité Bitcoin."
  },
  "jsonLd": {
    "organizationKnowsAbout": [
      "Opérations de nœud complet Bitcoin souverain",
      "Fourche Bitcoin Commons BLVM",
      "Contrôles de conformité Bitcoin des coopératives de crédit et CDFI",
      "Gouvernance maker/checker à double contrôle",
      "Journaux de preuves de conformité en annexe uniquement",
      "Listes autorisées d'intégration",
      "Conception des preuves des examens NCUA et FFIEC",
      "SOC 1 et SOC 2 contrôlent les passages pour piétons",
      "Cartographie des contrôles HIPAA, FERPA, NERC CIP, FedRAMP et CMMC"
    ],
    "softwareDescription": "Fork de conformité open source MIT de BTCDecoded/blvm fournissant un noyau de conformité Rust distinct pour le double contrôle, les journaux de preuves en annexe uniquement, les listes autorisées d'intégration, les exportations en lecture seule de l'examinateur et les refus de sécurité stricte (pas de garde de clé, d'envois de portefeuille de forme libre, de stockage PAN ou de génération de fichiers ACH).",
    "softwareKeywords": "Bitcoin, BLVM, Bitcoin Commons, contrôles de conformité, double contrôle, vérificateur de fabricant, preuves en annexe uniquement, coopérative de crédit, CDFI, Rust",
    "contactInstitutional": "mises à jour institutionnelles",
    "contactSecurity": "sécurité",
    "industryListName": "Bitcoin Quay cible les industries réglementées dans l'ordre de déploiement"
  }
} as SiteDictionary;
