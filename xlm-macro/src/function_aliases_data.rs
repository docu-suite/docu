// Localized Excel function identifiers from Microsoft Support documentation.
// Maintenance: .agents/skills/excel-function-aliases/SKILL.md (repository root).
// MS paths below are relative to https://support.microsoft.com/<locale>/.
// Names are uppercased; rows are sorted by (localized, canonical).
// Canonical names identify Excel functions, before internal runtime aliases.
pub(crate) const LOCALIZED_FUNCTION_ALIASES: &[LocalizedFunctionAlias] = &[
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "A",
        canonical: "AND",
        languages: &["cs"],
    },
    // MS: excel/functions/tocol-function
    LocalizedFunctionAlias {
        localized: "A.COL",
        canonical: "TOCOL",
        languages: &["it"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "AANG.DUUR",
        canonical: "MDURATION",
        languages: &["nl"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "AANTAL",
        canonical: "COUNT",
        languages: &["nl"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "AANTAL.LEGE.CELLEN",
        canonical: "COUNTBLANK",
        languages: &["nl"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "AANTALARG",
        canonical: "COUNTA",
        languages: &["nl"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "AANTALLEN.ALS",
        canonical: "COUNTIFS",
        languages: &["nl"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "AB.DARAB",
        canonical: "DCOUNT",
        languages: &["hu"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "AB.DARAB2",
        canonical: "DCOUNTA",
        languages: &["hu"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "AB.MAX",
        canonical: "DMAX",
        languages: &["hu"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "AB.MEZŐ",
        canonical: "DGET",
        languages: &["hu"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "AB.MIN",
        canonical: "DMIN",
        languages: &["hu"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "AB.SZORZAT",
        canonical: "DPRODUCT",
        languages: &["hu"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "AB.SZUM",
        canonical: "DSUM",
        languages: &["hu"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "AB.SZÓRÁS",
        canonical: "DSTDEV",
        languages: &["hu"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "AB.SZÓRÁS2",
        canonical: "DSTDEVP",
        languages: &["hu"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "AB.VAR",
        canonical: "DVAR",
        languages: &["hu"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "AB.VAR2",
        canonical: "DVARP",
        languages: &["hu"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "AB.ÁTLAG",
        canonical: "DAVERAGE",
        languages: &["hu"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "ABRUNDEN",
        canonical: "ROUNDDOWN",
        languages: &["de"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "ACHSENABSCHNITT",
        canonical: "INTERCEPT",
        languages: &["de"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "ADESSO",
        canonical: "NOW",
        languages: &["it"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "ADR.POŚR",
        canonical: "INDIRECT",
        languages: &["pl"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "ADRES",
        canonical: "ADDRESS",
        languages: &["nl", "pl", "tr"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "ADRESS",
        canonical: "ADDRESS",
        languages: &["sv"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "ADRESSE",
        canonical: "ADDRESS",
        languages: &["da", "de", "fr", "nb"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "AFKAST",
        canonical: "YIELD",
        languages: &["da"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "AFKAST.DISKONTO",
        canonical: "YIELDDISC",
        languages: &["da"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "AFKAST.UDLØBSDATO",
        canonical: "YIELDMAT",
        languages: &["da"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "AFKORT",
        canonical: "TRUNC",
        languages: &["da"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN",
        canonical: "ROUND",
        languages: &["nl"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.BENEDEN",
        canonical: "FLOOR",
        languages: &["nl"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.BENEDEN.NAUWKEURIG",
        canonical: "FLOOR.PRECISE",
        languages: &["nl"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.BENEDEN.WISK",
        canonical: "FLOOR.MATH",
        languages: &["nl"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.BOVEN",
        canonical: "CEILING",
        languages: &["nl"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.BOVEN.NAUWKEURIG",
        canonical: "CEILING.PRECISE",
        languages: &["nl"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.BOVEN.WISK",
        canonical: "CEILING.MATH",
        languages: &["nl"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.N.VEELVOUD",
        canonical: "MROUND",
        languages: &["nl"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.NAAR.BENEDEN",
        canonical: "ROUNDDOWN",
        languages: &["nl"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "AFRONDEN.NAAR.BOVEN",
        canonical: "ROUNDUP",
        languages: &["nl"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "AFRUND.BUND.MAT",
        canonical: "FLOOR.MATH",
        languages: &["da"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "AFRUND.GULV.PRECISE",
        canonical: "FLOOR.PRECISE",
        languages: &["da"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "AFW.ET.PRIJS",
        canonical: "ODDFPRICE",
        languages: &["nl"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "AFW.ET.REND",
        canonical: "ODDFYIELD",
        languages: &["nl"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "AFW.LT.PRIJS",
        canonical: "ODDLPRICE",
        languages: &["nl"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "AFW.LT.REND",
        canonical: "ODDLYIELD",
        languages: &["nl"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "AGGREGA",
        canonical: "AGGREGATE",
        languages: &["it"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "AGGREGAAT",
        canonical: "AGGREGATE",
        languages: &["nl"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "AGGREGAT",
        canonical: "AGGREGATE",
        languages: &["de"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "AGORA",
        canonical: "NOW",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "AGREGAR",
        canonical: "AGGREGATE",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "AGREGAT",
        canonical: "AGGREGATE",
        languages: &["fr"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "AGREGUJ",
        canonical: "AGGREGATE",
        languages: &["pl"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "AHORA",
        canonical: "NOW",
        languages: &["es"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "AIKA",
        canonical: "TIME",
        languages: &["fi"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "AIKA_ARVO",
        canonical: "TIMEVALUE",
        languages: &["fi"],
    },
    // MS: excel/functions/unique-function
    LocalizedFunctionAlias {
        localized: "AINUTKERTAISET.ARVOT",
        canonical: "UNIQUE",
        languages: &["fi"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "AKKUM.HOVEDSTOL",
        canonical: "CUMPRINC",
        languages: &["da"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "AKKUM.RENTE",
        canonical: "CUMIPMT",
        languages: &["da"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "ALANSAY",
        canonical: "AREAS",
        languages: &["tr"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "ALAP",
        canonical: "BASE",
        languages: &["hu"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "ALEA",
        canonical: "RAND",
        languages: &["fr"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "ALEA.ENTRE.BORNES",
        canonical: "RANDBETWEEN",
        languages: &["fr"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "ALEATORIO",
        canonical: "RAND",
        languages: &["es"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "ALEATORIO.ENTRE",
        canonical: "RANDBETWEEN",
        languages: &["es"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "ALEATÓRIO",
        canonical: "RAND",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "ALEATÓRIOENTRE",
        canonical: "RANDBETWEEN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "ALS",
        canonical: "IF",
        languages: &["nl"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "ALS.FOUT",
        canonical: "IFERROR",
        languages: &["nl"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "ALS.NB",
        canonical: "IFNA",
        languages: &["nl"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "ALS.VOORWAARDEN",
        canonical: "IFS",
        languages: &["nl"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "ALTTOPLAM",
        canonical: "SUBTOTAL",
        languages: &["tr"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "ALUEET",
        canonical: "AREAS",
        languages: &["fi"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "AMBIENTE.INFO",
        canonical: "INFO",
        languages: &["it"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "AMMORT",
        canonical: "DDB",
        languages: &["it"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "AMMORT.ANNUO",
        canonical: "SYD",
        languages: &["it"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "AMMORT.COST",
        canonical: "SLN",
        languages: &["it"],
    },
    // MS: excel/functions/amordegrc-function
    LocalizedFunctionAlias {
        localized: "AMMORT.DEGR",
        canonical: "AMORDEGRC",
        languages: &["it"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "AMMORT.FISSO",
        canonical: "DB",
        languages: &["it"],
    },
    // MS: excel/functions/amorlinc-function
    LocalizedFunctionAlias {
        localized: "AMMORT.PER",
        canonical: "AMORLINC",
        languages: &["it"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "AMMORT.VAR",
        canonical: "VDB",
        languages: &["it"],
    },
    // MS: excel/functions/amordegrc-function
    LocalizedFunctionAlias {
        localized: "AMORDEGRK",
        canonical: "AMORDEGRC",
        languages: &["de"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "AMORLIN",
        canonical: "SLN",
        languages: &["fr"],
    },
    // MS: excel/functions/amorlinc-function
    LocalizedFunctionAlias {
        localized: "AMORLINEARK",
        canonical: "AMORLINC",
        languages: &["de"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "AMORT",
        canonical: "PPMT",
        languages: &["nb"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "AMORT",
        canonical: "SLN",
        languages: &["pt"],
    },
    // MS: excel/functions/amorlinc-function
    LocalizedFunctionAlias {
        localized: "AMORT.LIN",
        canonical: "AMORLINC",
        languages: &["pl"],
    },
    // MS: excel/functions/amordegrc-function
    LocalizedFunctionAlias {
        localized: "AMORT.NIELIN",
        canonical: "AMORDEGRC",
        languages: &["pl"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "AMORTD",
        canonical: "SYD",
        languages: &["pt"],
    },
    // MS: excel/functions/amorlinc-function
    LocalizedFunctionAlias {
        localized: "AMORTIZ.LIN",
        canonical: "AMORLINC",
        languages: &["es"],
    },
    // MS: excel/functions/amordegrc-function
    LocalizedFunctionAlias {
        localized: "AMORTIZ.PROGRE",
        canonical: "AMORDEGRC",
        languages: &["es"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "ANA_PARA_ÖDEMESİ",
        canonical: "PPMT",
        languages: &["tr"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "ANBD",
        canonical: "XNPV",
        languages: &["tr"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "ANNEE",
        canonical: "YEAR",
        languages: &["fr"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "ANNO",
        canonical: "YEAR",
        languages: &["it"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "ANNUITET",
        canonical: "PMT",
        languages: &["nb"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "ANNULLA.SPAZI",
        canonical: "TRIM",
        languages: &["it"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "ANO",
        canonical: "YEAR",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "ANTAL",
        canonical: "COUNT",
        languages: &["sv"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "ANTAL.ARBEJDSDAGE",
        canonical: "NETWORKDAYS",
        languages: &["da"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "ANTAL.ARBEJDSDAGE.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["da"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "ANTAL.BLANKE",
        canonical: "COUNTBLANK",
        languages: &["da"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "ANTAL.OMF",
        canonical: "COUNTIFS",
        languages: &["sv"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "ANTAL.TOMMA",
        canonical: "COUNTBLANK",
        languages: &["sv"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "ANTALBLAD",
        canonical: "SHEETS",
        languages: &["sv"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "ANTALL",
        canonical: "COUNT",
        languages: &["nb"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "ANTALL.ARK",
        canonical: "SHEETS",
        languages: &["nb"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "ANTALL.HVIS.SETT",
        canonical: "COUNTIFS",
        languages: &["nb"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "ANTALLA",
        canonical: "COUNTA",
        languages: &["nb"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "ANTALV",
        canonical: "COUNTA",
        languages: &["sv"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "ANZAHL",
        canonical: "COUNT",
        languages: &["de"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "ANZAHL2",
        canonical: "COUNTA",
        languages: &["de"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "ANZAHLLEEREZELLEN",
        canonical: "COUNTBLANK",
        languages: &["de"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "ARA",
        canonical: "LOOKUP",
        languages: &["tr"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARAB",
        canonical: "ARABIC",
        languages: &["hu"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "ARAB",
        canonical: "SEARCHB",
        languages: &["tr"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARABIA",
        canonical: "ARABIC",
        languages: &["fi"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARABISCH",
        canonical: "ARABIC",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARABISK",
        canonical: "ARABIC",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARABISKA",
        canonical: "ARABIC",
        languages: &["sv"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARABO",
        canonical: "ARABIC",
        languages: &["it"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARABSKIE",
        canonical: "ARABIC",
        languages: &["pl"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "ARALIKBİRLEŞTİR",
        canonical: "CONCAT",
        languages: &["tr"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARAP",
        canonical: "ARABIC",
        languages: &["tr"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "ARBEIDSDAG",
        canonical: "WORKDAY",
        languages: &["nb"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "ARBEIDSDAG.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["nb"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "ARBEITSTAG",
        canonical: "WORKDAY",
        languages: &["de"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "ARBEITSTAG.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["de"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "ARBEJDSDAG",
        canonical: "WORKDAY",
        languages: &["da"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "ARBEJDSDAG.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["da"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "ARBETSDAGAR",
        canonical: "WORKDAY",
        languages: &["sv"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "ARBETSDAGAR.INT",
        canonical: "WORKDAY.INTL",
        languages: &["sv"],
    },
    // MS: excel/functions/acos-function
    LocalizedFunctionAlias {
        localized: "ARCCOS",
        canonical: "ACOS",
        languages: &["cs", "da", "de", "hu", "it", "nb", "sv"],
    },
    // MS: excel/functions/acosh-function
    LocalizedFunctionAlias {
        localized: "ARCCOSH",
        canonical: "ACOSH",
        languages: &["cs", "da", "it", "nb"],
    },
    // MS: excel/functions/acosh-function
    LocalizedFunctionAlias {
        localized: "ARCCOSHYP",
        canonical: "ACOSH",
        languages: &["de"],
    },
    // MS: excel/functions/acot-function
    LocalizedFunctionAlias {
        localized: "ARCCOT",
        canonical: "ACOT",
        languages: &["da", "de", "hu", "it", "sv"],
    },
    // MS: excel/functions/acoth-function
    LocalizedFunctionAlias {
        localized: "ARCCOTH",
        canonical: "ACOTH",
        languages: &["da", "hu", "it", "sv"],
    },
    // MS: excel/functions/acoth-function
    LocalizedFunctionAlias {
        localized: "ARCCOTHYP",
        canonical: "ACOTH",
        languages: &["de"],
    },
    // MS: excel/functions/asin-function
    LocalizedFunctionAlias {
        localized: "ARCSEN",
        canonical: "ASIN",
        languages: &["it"],
    },
    // MS: excel/functions/asinh-function
    LocalizedFunctionAlias {
        localized: "ARCSENH",
        canonical: "ASINH",
        languages: &["it"],
    },
    // MS: excel/functions/asin-function
    LocalizedFunctionAlias {
        localized: "ARCSIN",
        canonical: "ASIN",
        languages: &["cs", "da", "de", "hu", "nb"],
    },
    // MS: excel/functions/asinh-function
    LocalizedFunctionAlias {
        localized: "ARCSINH",
        canonical: "ASINH",
        languages: &["cs", "da", "nb"],
    },
    // MS: excel/functions/asinh-function
    LocalizedFunctionAlias {
        localized: "ARCSINHYP",
        canonical: "ASINH",
        languages: &["de"],
    },
    // MS: excel/functions/atan-function
    LocalizedFunctionAlias {
        localized: "ARCTAN",
        canonical: "ATAN",
        languages: &["da", "de", "hu", "it", "nb", "sv"],
    },
    // MS: excel/functions/atan2-function
    LocalizedFunctionAlias {
        localized: "ARCTAN.2",
        canonical: "ATAN2",
        languages: &["it"],
    },
    // MS: excel/functions/atan2-function
    LocalizedFunctionAlias {
        localized: "ARCTAN2",
        canonical: "ATAN2",
        languages: &["da", "de", "hu", "nb"],
    },
    // MS: excel/functions/atanh-function
    LocalizedFunctionAlias {
        localized: "ARCTANH",
        canonical: "ATANH",
        languages: &["da", "it", "nb", "sv"],
    },
    // MS: excel/functions/atanh-function
    LocalizedFunctionAlias {
        localized: "ARCTANHYP",
        canonical: "ATANH",
        languages: &["de"],
    },
    // MS: excel/functions/atan-function
    LocalizedFunctionAlias {
        localized: "ARCTG",
        canonical: "ATAN",
        languages: &["cs"],
    },
    // MS: excel/functions/atan2-function
    LocalizedFunctionAlias {
        localized: "ARCTG2",
        canonical: "ATAN2",
        languages: &["cs"],
    },
    // MS: excel/functions/atanh-function
    LocalizedFunctionAlias {
        localized: "ARCTGH",
        canonical: "ATANH",
        languages: &["cs"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "AREE",
        canonical: "AREAS",
        languages: &["it"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "ARG.LICZBY.ZESP",
        canonical: "IMARGUMENT",
        languages: &["pl"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "ARK",
        canonical: "SHEET",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "ARK.FLERE",
        canonical: "SHEETS",
        languages: &["da"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "ARKUSZ",
        canonical: "SHEET",
        languages: &["pl"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "ARKUSZE",
        canonical: "SHEETS",
        languages: &["pl"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "ARRED",
        canonical: "ROUND",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "ARRED.DEFEITO",
        canonical: "FLOOR",
        languages: &["pt"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "ARRED.DEFEITO.MAT",
        canonical: "FLOOR.MATH",
        languages: &["pt"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "ARRED.DEFEITO.PRECISO",
        canonical: "FLOOR.PRECISE",
        languages: &["pt"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ARRED.EXCESSO.ISO",
        canonical: "ISO.CEILING",
        languages: &["pt"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "ARRED.EXCESSO.MAT",
        canonical: "CEILING.MATH",
        languages: &["pt"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "ARRED.EXCESSO.PRECISO",
        canonical: "CEILING.PRECISE",
        languages: &["pt"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "ARRED.PARA.BAIXO",
        canonical: "ROUNDDOWN",
        languages: &["pt"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "ARRED.PARA.CIMA",
        canonical: "ROUNDUP",
        languages: &["pt"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "ARREDMULTB",
        canonical: "FLOOR",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "ARREDMULTB.MAT",
        canonical: "FLOOR.MATH",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "ARREDMULTB.PRECISO",
        canonical: "FLOOR.PRECISE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "ARREDONDAR.PARA.BAIXO",
        canonical: "ROUNDDOWN",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "ARREDONDAR.PARA.CIMA",
        canonical: "ROUNDUP",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "ARRONDI",
        canonical: "ROUND",
        languages: &["fr"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "ARRONDI.AU.MULTIPLE",
        canonical: "MROUND",
        languages: &["fr"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "ARRONDI.INF",
        canonical: "ROUNDDOWN",
        languages: &["fr"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "ARRONDI.SUP",
        canonical: "ROUNDUP",
        languages: &["fr"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA",
        canonical: "ROUND",
        languages: &["it"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.DIFETTO",
        canonical: "FLOOR",
        languages: &["it"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.DIFETTO.MAT",
        canonical: "FLOOR.MATH",
        languages: &["it"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.DIFETTO.PRECISA",
        canonical: "FLOOR.PRECISE",
        languages: &["it"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.ECCESSO",
        canonical: "CEILING",
        languages: &["it"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.ECCESSO.MAT",
        canonical: "CEILING.MATH",
        languages: &["it"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.ECCESSO.PRECISA",
        canonical: "CEILING.PRECISE",
        languages: &["it"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.MULTIPLO",
        canonical: "MROUND",
        languages: &["it"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.PER.DIF",
        canonical: "ROUNDDOWN",
        languages: &["it"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "ARROTONDA.PER.ECC",
        canonical: "ROUNDUP",
        languages: &["it"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "ARRUMAR",
        canonical: "TRIM",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "ARVO",
        canonical: "VALUE",
        languages: &["fi"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "ARVO.TEKSTIKSI",
        canonical: "VALUETOTEXT",
        languages: &["fi"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "ARVON.MUKAAN",
        canonical: "RANK",
        languages: &["fi"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "ARVON.MUKAAN.KESKIARVO",
        canonical: "RANK.AVG",
        languages: &["fi"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "ARVON.MUKAAN.TASAN",
        canonical: "RANK.EQ",
        languages: &["fi"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ARÁBICO",
        canonical: "ARABIC",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "ASELECT",
        canonical: "RAND",
        languages: &["nl"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "ASELECTTUSSEN",
        canonical: "RANDBETWEEN",
        languages: &["nl"],
    },
    // MS: excel/functions/asin-function
    LocalizedFunctionAlias {
        localized: "ASEN",
        canonical: "ASIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/asinh-function
    LocalizedFunctionAlias {
        localized: "ASENH",
        canonical: "ASINH",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/asin-function
    LocalizedFunctionAlias {
        localized: "ASENO",
        canonical: "ASIN",
        languages: &["es"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "ASIMMETRIA",
        canonical: "SKEW",
        languages: &["it"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "ASIMMETRIA.P",
        canonical: "SKEW.P",
        languages: &["it"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "ASSEMB.H",
        canonical: "HSTACK",
        languages: &["fr"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "ASSEMB.V",
        canonical: "VSTACK",
        languages: &["fr"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "ASTEET",
        canonical: "DEGREES",
        languages: &["fi"],
    },
    // MS: excel/functions/asin-function
    LocalizedFunctionAlias {
        localized: "ASİN",
        canonical: "ASIN",
        languages: &["tr"],
    },
    // MS: excel/functions/asinh-function
    LocalizedFunctionAlias {
        localized: "ASİNH",
        canonical: "ASINH",
        languages: &["tr"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "AUFGELZINS",
        canonical: "ACCRINT",
        languages: &["de"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "AUFGELZINSF",
        canonical: "ACCRINTM",
        languages: &["de"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "AUFRUNDEN",
        canonical: "ROUNDUP",
        languages: &["de"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "AUJOURDHUI",
        canonical: "TODAY",
        languages: &["fr"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "AUSZAHLUNG",
        canonical: "RECEIVED",
        languages: &["de"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "AVKAST",
        canonical: "YIELD",
        languages: &["nb"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "AVKAST.DISKONTERT",
        canonical: "YIELDDISC",
        languages: &["nb"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "AVKAST.FORFALL",
        canonical: "YIELDMAT",
        languages: &["nb"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "AVKORT",
        canonical: "TRUNC",
        languages: &["nb"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "AVKORTA",
        canonical: "TRUNC",
        languages: &["sv"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "AVKPÅINVEST",
        canonical: "RRI",
        languages: &["sv"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "AVRUND",
        canonical: "ROUND",
        languages: &["nb"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "AVRUND.GJELDENDE.MULTIPLUM",
        canonical: "CEILING",
        languages: &["nb"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "AVRUND.GJELDENDE.MULTIPLUM.NED",
        canonical: "FLOOR",
        languages: &["nb"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "AVRUND.GJELDENDE.MULTIPLUM.NED.MATEMATISK",
        canonical: "FLOOR.MATH",
        languages: &["nb"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "AVRUND.GJELDENDE.MULTIPLUM.NED.PRESIS",
        canonical: "FLOOR.PRECISE",
        languages: &["nb"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "AVRUND.GJELDENDE.MULTIPLUM.OPP.MATEMATISK",
        canonical: "CEILING.MATH",
        languages: &["nb"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "AVRUND.GJELDENDE.MULTIPLUM.PRESIS",
        canonical: "CEILING.PRECISE",
        languages: &["nb"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "AVRUND.NED",
        canonical: "ROUNDDOWN",
        languages: &["nb"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "AVRUND.OPP",
        canonical: "ROUNDUP",
        languages: &["nb"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "AVRUND.TIL.ODDETALL",
        canonical: "ODD",
        languages: &["nb"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "AVRUND.TIL.PARTALL",
        canonical: "EVEN",
        languages: &["nb"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "AVRUNDA.NEDÅT",
        canonical: "ROUNDDOWN",
        languages: &["sv"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "AVRUNDA.UPPÅT",
        canonical: "ROUNDUP",
        languages: &["sv"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "AVVIK.KVADRERT",
        canonical: "DEVSQ",
        languages: &["nb"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "AVVIKFP.AVKASTNING",
        canonical: "ODDFYIELD",
        languages: &["nb"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "AVVIKFP.PRIS",
        canonical: "ODDFPRICE",
        languages: &["nb"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "AVVIKSP.AVKASTNING",
        canonical: "ODDLYIELD",
        languages: &["nb"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "AVVIKSP.PRIS",
        canonical: "ODDLPRICE",
        languages: &["nb"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "AY",
        canonical: "MONTH",
        languages: &["tr"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "AZALANBAKİYE",
        canonical: "DB",
        languages: &["tr"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "AZONOS",
        canonical: "EXACT",
        languages: &["hu"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "AÑO",
        canonical: "YEAR",
        languages: &["es"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "AİÇVERİMORANI",
        canonical: "XIRR",
        languages: &["tr"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "AŞAĞIYUVARLA",
        canonical: "ROUNDDOWN",
        languages: &["tr"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "BAHT.TEKST",
        canonical: "BAHTTEXT",
        languages: &["nl"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "BAHTMETİN",
        canonical: "BAHTTEXT",
        languages: &["tr"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "BAHTSZÖVEG",
        canonical: "BAHTTEXT",
        languages: &["hu"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "BAHTTEKST",
        canonical: "BAHTTEXT",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "BAHTTEKSTI",
        canonical: "BAHTTEXT",
        languages: &["fi"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "BAHTTESTO",
        canonical: "BAHTTEXT",
        languages: &["it"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "BAL",
        canonical: "LEFT",
        languages: &["hu"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "BAL2",
        canonical: "LEFTB",
        languages: &["hu"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "BAS",
        canonical: "BASE",
        languages: &["sv"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "BASIKLIK",
        canonical: "KURT",
        languages: &["tr"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "BASIS",
        canonical: "BASE",
        languages: &["da", "de", "nl"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "BAT.TEKST",
        canonical: "BAHTTEXT",
        languages: &["pl"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "BAĞ_DEĞ_DOLU_SAY",
        canonical: "COUNTA",
        languages: &["tr"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "BAĞ_DEĞ_SAY",
        canonical: "COUNT",
        languages: &["tr"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "BD",
        canonical: "DB",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "BD",
        canonical: "PV",
        languages: &["tr"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "BD.ILE.REKORDÓW",
        canonical: "DCOUNT",
        languages: &["pl"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "BD.ILE.REKORDÓW.A",
        canonical: "DCOUNTA",
        languages: &["pl"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "BD.ILOCZYN",
        canonical: "DPRODUCT",
        languages: &["pl"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "BD.MAX",
        canonical: "DMAX",
        languages: &["pl"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "BD.MIN",
        canonical: "DMIN",
        languages: &["pl"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "BD.ODCH.STANDARD",
        canonical: "DSTDEV",
        languages: &["pl"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "BD.ODCH.STANDARD.POPUL",
        canonical: "DSTDEVP",
        languages: &["pl"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "BD.POLE",
        canonical: "DGET",
        languages: &["pl"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "BD.SUMA",
        canonical: "DSUM",
        languages: &["pl"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "BD.WARIANCJA",
        canonical: "DVAR",
        languages: &["pl"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "BD.WARIANCJA.POPUL",
        canonical: "DVARP",
        languages: &["pl"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "BD.ŚREDNIA",
        canonical: "DAVERAGE",
        languages: &["pl"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "BDCONTAR",
        canonical: "DCOUNT",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "BDCONTAR.VAL",
        canonical: "DCOUNTA",
        languages: &["pt"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "BDCONTARA",
        canonical: "DCOUNTA",
        languages: &["es", "pt-BR"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "BDD",
        canonical: "DDB",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "BDDESVEST",
        canonical: "DSTDEV",
        languages: &["es"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "BDDESVESTP",
        canonical: "DSTDEVP",
        languages: &["es"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "BDDESVPA",
        canonical: "DSTDEVP",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "BDDESVPAD",
        canonical: "DSTDEV",
        languages: &["pt"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "BDDESVPADP",
        canonical: "DSTDEVP",
        languages: &["pt"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "BDECARTYPE",
        canonical: "DSTDEV",
        languages: &["fr"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "BDECARTYPEP",
        canonical: "DSTDEVP",
        languages: &["fr"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "BDEST",
        canonical: "DSTDEV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "BDEXTRAER",
        canonical: "DGET",
        languages: &["es"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "BDEXTRAIR",
        canonical: "DGET",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "BDLIRE",
        canonical: "DGET",
        languages: &["fr"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "BDMAX",
        canonical: "DMAX",
        languages: &["es", "fr"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "BDMIN",
        canonical: "DMIN",
        languages: &["es", "fr"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "BDMOYENNE",
        canonical: "DAVERAGE",
        languages: &["fr"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "BDMULTIPL",
        canonical: "DPRODUCT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "BDMÁX",
        canonical: "DMAX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "BDMÉDIA",
        canonical: "DAVERAGE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "BDMÍN",
        canonical: "DMIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "BDNB",
        canonical: "DCOUNT",
        languages: &["fr"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "BDNBVAL",
        canonical: "DCOUNTA",
        languages: &["fr"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "BDOBTER",
        canonical: "DGET",
        languages: &["pt"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "BDPRODUCTO",
        canonical: "DPRODUCT",
        languages: &["es"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "BDPRODUIT",
        canonical: "DPRODUCT",
        languages: &["fr"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "BDPROMEDIO",
        canonical: "DAVERAGE",
        languages: &["es"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "BDSOMA",
        canonical: "DSUM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "BDSOMME",
        canonical: "DSUM",
        languages: &["fr"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "BDSUMA",
        canonical: "DSUM",
        languages: &["es"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "BDV",
        canonical: "VDB",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "BDVAR",
        canonical: "DVAR",
        languages: &["es", "fr", "pt"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "BDVAREST",
        canonical: "DVAR",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "BDVARP",
        canonical: "DVARP",
        languages: &["es", "fr", "pt", "pt-BR"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BEETA.JAKAUMA",
        canonical: "BETA.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "BEETA.KÄÄNT",
        canonical: "BETA.INV",
        languages: &["fi"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "BEETAJAKAUMA",
        canonical: "BETADIST",
        languages: &["fi"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "BEETAJAKAUMA.KÄÄNT",
        canonical: "BETAINV",
        languages: &["fi"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "BEGINLETTERS",
        canonical: "PROPER",
        languages: &["nl"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "BELOPP",
        canonical: "RECEIVED",
        languages: &["sv"],
    },
    // MS: excel/functions/unique-function
    LocalizedFunctionAlias {
        localized: "BENZERSİZ",
        canonical: "UNIQUE",
        languages: &["tr"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "BEREICH.VERSCHIEBEN",
        canonical: "OFFSET",
        languages: &["de"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "BEREICHE",
        canonical: "AREAS",
        languages: &["de"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "BEREIKEN",
        canonical: "AREAS",
        languages: &["nl"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "BESINIR",
        canonical: "GESTEP",
        languages: &["tr"],
    },
    // MS: excel/functions/besseli-function
    LocalizedFunctionAlias {
        localized: "BESSEL.I",
        canonical: "BESSELI",
        languages: &["it", "nl", "pl"],
    },
    // MS: excel/functions/besselj-function
    LocalizedFunctionAlias {
        localized: "BESSEL.J",
        canonical: "BESSELJ",
        languages: &["it", "nl", "pl"],
    },
    // MS: excel/functions/besselk-function
    LocalizedFunctionAlias {
        localized: "BESSEL.K",
        canonical: "BESSELK",
        languages: &["it", "nl", "pl"],
    },
    // MS: excel/functions/bessely-function
    LocalizedFunctionAlias {
        localized: "BESSEL.Y",
        canonical: "BESSELY",
        languages: &["it", "nl", "pl"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "BESTIMMTHEITSMASS",
        canonical: "RSQ",
        languages: &["de"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "BET",
        canonical: "PMT",
        languages: &["nl"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "BETA.ACUM.INV",
        canonical: "BETAINV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BETA.DAĞ",
        canonical: "BETA.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BETA.FORDELING",
        canonical: "BETA.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "BETA.FORDELING",
        canonical: "BETADIST",
        languages: &["nb"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BETA.FORDELING.N",
        canonical: "BETA.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BETA.FÖRD",
        canonical: "BETA.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "BETA.INVERSE",
        canonical: "BETAINV",
        languages: &["fr"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "BETA.INVERSE.N",
        canonical: "BETA.INV",
        languages: &["fr"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "BETA.TERS",
        canonical: "BETA.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BETA.VERD",
        canonical: "BETA.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BETA.VERT",
        canonical: "BETA.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "BETADAĞ",
        canonical: "BETADIST",
        languages: &["tr"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "BETAFORDELING",
        canonical: "BETADIST",
        languages: &["da"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "BETATERS",
        canonical: "BETAINV",
        languages: &["tr"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "BETAVERD",
        canonical: "BETADIST",
        languages: &["nl"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "BETAVERT",
        canonical: "BETADIST",
        languages: &["de"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "BETROUWBAARHEID",
        canonical: "CONFIDENCE",
        languages: &["nl"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BIN.A.DEC",
        canonical: "BIN2DEC",
        languages: &["es"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BIN.A.HEX",
        canonical: "BIN2HEX",
        languages: &["es"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BIN.A.OCT",
        canonical: "BIN2OCT",
        languages: &["es"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BIN.DEC",
        canonical: "BIN2DEC",
        languages: &["hu"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BIN.HEX",
        canonical: "BIN2HEX",
        languages: &["hu"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BIN.N.DEC",
        canonical: "BIN2DEC",
        languages: &["nl"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BIN.N.HEX",
        canonical: "BIN2HEX",
        languages: &["nl"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BIN.N.OCT",
        canonical: "BIN2OCT",
        languages: &["nl"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BIN.OKT",
        canonical: "BIN2OCT",
        languages: &["hu"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BIN.TIL.DEC",
        canonical: "BIN2DEC",
        languages: &["da"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BIN.TIL.HEX",
        canonical: "BIN2HEX",
        languages: &["da"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BIN.TIL.OKT",
        canonical: "BIN2OCT",
        languages: &["da"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BIN.TILL.DEC",
        canonical: "BIN2DEC",
        languages: &["sv"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BIN.TILL.HEX",
        canonical: "BIN2HEX",
        languages: &["sv"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BIN.TILL.OKT",
        canonical: "BIN2OCT",
        languages: &["sv"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BINADEC",
        canonical: "BIN2DEC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BINAHEX",
        canonical: "BIN2HEX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BINAOCT",
        canonical: "BIN2OCT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BINARIO.DECIMALE",
        canonical: "BIN2DEC",
        languages: &["it"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BINARIO.HEX",
        canonical: "BIN2HEX",
        languages: &["it"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BINARIO.OCT",
        canonical: "BIN2OCT",
        languages: &["it"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BINDEC",
        canonical: "BIN2DEC",
        languages: &["fr"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BINDES",
        canonical: "BIN2DEC",
        languages: &["fi"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BINHEKSA",
        canonical: "BIN2HEX",
        languages: &["fi"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BINHEX",
        canonical: "BIN2HEX",
        languages: &["fr"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BININDEZ",
        canonical: "BIN2DEC",
        languages: &["de"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BININHEX",
        canonical: "BIN2HEX",
        languages: &["de"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BININOKT",
        canonical: "BIN2OCT",
        languages: &["de"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BINOCT",
        canonical: "BIN2OCT",
        languages: &["fr"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BINOKT",
        canonical: "BIN2OCT",
        languages: &["fi"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "BINOM.CRIT",
        canonical: "CRITBINOM",
        languages: &["es"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BINOM.ELOSZL",
        canonical: "BINOM.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BINOM.ELOSZL.TART",
        canonical: "BINOM.DIST.RANGE",
        languages: &["hu"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BINOM.ELOSZLÁS",
        canonical: "BINOMDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BINOM.FORDELING",
        canonical: "BINOMDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BINOM.FORDELING.N",
        canonical: "BINOM.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BINOM.FORDELING.OMRÅDE",
        canonical: "BINOM.DIST.RANGE",
        languages: &["nb"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BINOM.FÖRD",
        canonical: "BINOM.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BINOM.FÖRD.INTERVALL",
        canonical: "BINOM.DIST.RANGE",
        languages: &["sv"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "BINOM.INVERZ",
        canonical: "BINOM.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BINOM.VERD",
        canonical: "BINOM.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BINOM.VERD.BEREIK",
        canonical: "BINOM.DIST.RANGE",
        languages: &["nl"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BINOM.VERT",
        canonical: "BINOM.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BINOM.VERT.BEREICH",
        canonical: "BINOM.DIST.RANGE",
        languages: &["de"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BINOMFÖRD",
        canonical: "BINOMDIST",
        languages: &["sv"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BINOMI.JAKAUMA",
        canonical: "BINOM.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BINOMI.JAKAUMA.ALUE",
        canonical: "BINOM.DIST.RANGE",
        languages: &["fi"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BINOMIAL.DIST.INTERVAL",
        canonical: "BINOM.DIST.RANGE",
        languages: &["da"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BINOMIAL.FORDELING",
        canonical: "BINOM.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "BINOMIAL.INV",
        canonical: "BINOM.INV",
        languages: &["da"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "BINOMIALE.INV",
        canonical: "BINOM.INV",
        languages: &["nl"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BINOMIALE.VERD",
        canonical: "BINOMDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BINOMIALFORDELING",
        canonical: "BINOMDIST",
        languages: &["da"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BINOMIJAKAUMA",
        canonical: "BINOMDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "BINOMIJAKAUMA.KRIT",
        canonical: "CRITBINOM",
        languages: &["fi"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "BINOMIJAKAUMA.KÄÄNT",
        canonical: "BINOM.INV",
        languages: &["fi"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "BINOMIJAKAUMA.NEG",
        canonical: "NEGBINOMDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BINOMVERT",
        canonical: "BINOMDIST",
        languages: &["de"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "BINTILDES",
        canonical: "BIN2DEC",
        languages: &["nb"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "BINTILHEKS",
        canonical: "BIN2HEX",
        languages: &["nb"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "BINTILOKT",
        canonical: "BIN2OCT",
        languages: &["nb"],
    },
    // MS: excel/functions/drop-function
    LocalizedFunctionAlias {
        localized: "BIRAK",
        canonical: "DROP",
        languages: &["tr"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BIT.BAL.ELTOL",
        canonical: "BITLSHIFT",
        languages: &["hu"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BIT.DESPLDCHA",
        canonical: "BITRSHIFT",
        languages: &["es"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BIT.DESPLIZQDA",
        canonical: "BITLSHIFT",
        languages: &["es"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BIT.E",
        canonical: "BITAND",
        languages: &["pt"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BIT.EN",
        canonical: "BITAND",
        languages: &["nl"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BIT.EX.OF",
        canonical: "BITXOR",
        languages: &["nl"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BIT.JOBB.ELTOL",
        canonical: "BITRSHIFT",
        languages: &["hu"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BIT.O",
        canonical: "BITOR",
        languages: &["es"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BIT.OF",
        canonical: "BITOR",
        languages: &["nl"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BIT.OU",
        canonical: "BITOR",
        languages: &["pt"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BIT.PRZESUNIĘCIE.W.LEWO",
        canonical: "BITLSHIFT",
        languages: &["pl"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BIT.PRZESUNIĘCIE.W.PRAWO",
        canonical: "BITRSHIFT",
        languages: &["pl"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BIT.SPOSTA.DX",
        canonical: "BITRSHIFT",
        languages: &["it"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BIT.SPOSTA.SX",
        canonical: "BITLSHIFT",
        languages: &["it"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BIT.VAGY",
        canonical: "BITOR",
        languages: &["hu"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BIT.VERSCHUIF.LINKS",
        canonical: "BITLSHIFT",
        languages: &["nl"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BIT.VERSCHUIF.RECHTS",
        canonical: "BITRSHIFT",
        languages: &["nl"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BIT.XO",
        canonical: "BITXOR",
        languages: &["es"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BIT.XOU",
        canonical: "BITXOR",
        languages: &["pt"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BIT.XVAGY",
        canonical: "BITXOR",
        languages: &["hu"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BIT.Y",
        canonical: "BITAND",
        languages: &["es"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BIT.ÉS",
        canonical: "BITAND",
        languages: &["hu"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BITDECALD",
        canonical: "BITRSHIFT",
        languages: &["fr"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BITDECALG",
        canonical: "BITLSHIFT",
        languages: &["fr"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BITDESL.DIR",
        canonical: "BITRSHIFT",
        languages: &["pt"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BITDESL.ESQ",
        canonical: "BITLSHIFT",
        languages: &["pt"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BITEKSKLUSIVELLER",
        canonical: "BITXOR",
        languages: &["nb"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BITELLER",
        canonical: "BITOR",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BITET",
        canonical: "BITAND",
        languages: &["fr"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BITHFORSKYV",
        canonical: "BITRSHIFT",
        languages: &["nb"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BITHSKIFT",
        canonical: "BITRSHIFT",
        languages: &["sv"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BITLSKIFT",
        canonical: "BITLSHIFT",
        languages: &["da"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BITLVERSCHIEB",
        canonical: "BITLSHIFT",
        languages: &["de"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BITOCH",
        canonical: "BITAND",
        languages: &["sv"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BITODER",
        canonical: "BITOR",
        languages: &["de"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BITOG",
        canonical: "BITAND",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BITOU",
        canonical: "BITOR",
        languages: &["fr"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BITOUEXCLUSIF",
        canonical: "BITXOR",
        languages: &["fr"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BITRSKIFT",
        canonical: "BITRSHIFT",
        languages: &["da"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BITRVERSCHIEB",
        canonical: "BITRSHIFT",
        languages: &["de"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BITTI.EHDOTON.TAI",
        canonical: "BITXOR",
        languages: &["fi"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BITTI.JA",
        canonical: "BITAND",
        languages: &["fi"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BITTI.SIIRTO.O",
        canonical: "BITRSHIFT",
        languages: &["fi"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BITTI.SIIRTO.V",
        canonical: "BITLSHIFT",
        languages: &["fi"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BITTI.TAI",
        canonical: "BITOR",
        languages: &["fi"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BITUND",
        canonical: "BITAND",
        languages: &["de"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BITVFORSKYV",
        canonical: "BITLSHIFT",
        languages: &["nb"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BITVSKIFT",
        canonical: "BITLSHIFT",
        languages: &["sv"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BITXELLER",
        canonical: "BITXOR",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BITXODER",
        canonical: "BITXOR",
        languages: &["de"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "BLAD",
        canonical: "SHEET",
        languages: &["nl", "sv"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "BLADEN",
        canonical: "SHEETS",
        languages: &["nl"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "BLATT",
        canonical: "SHEET",
        languages: &["de"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "BLÄTTER",
        canonical: "SHEETS",
        languages: &["de"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "BMR",
        canonical: "IRR",
        languages: &["hu"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "BOGENMASS",
        canonical: "RADIANS",
        languages: &["de"],
    },
    // MS: excel/functions/acos-function
    LocalizedFunctionAlias {
        localized: "BOOGCOS",
        canonical: "ACOS",
        languages: &["nl"],
    },
    // MS: excel/functions/acosh-function
    LocalizedFunctionAlias {
        localized: "BOOGCOSH",
        canonical: "ACOSH",
        languages: &["nl"],
    },
    // MS: excel/functions/acot-function
    LocalizedFunctionAlias {
        localized: "BOOGCOT",
        canonical: "ACOT",
        languages: &["nl"],
    },
    // MS: excel/functions/acoth-function
    LocalizedFunctionAlias {
        localized: "BOOGCOTH",
        canonical: "ACOTH",
        languages: &["nl"],
    },
    // MS: excel/functions/asin-function
    LocalizedFunctionAlias {
        localized: "BOOGSIN",
        canonical: "ASIN",
        languages: &["nl"],
    },
    // MS: excel/functions/asinh-function
    LocalizedFunctionAlias {
        localized: "BOOGSINH",
        canonical: "ASINH",
        languages: &["nl"],
    },
    // MS: excel/functions/atan-function
    LocalizedFunctionAlias {
        localized: "BOOGTAN",
        canonical: "ATAN",
        languages: &["nl"],
    },
    // MS: excel/functions/atan2-function
    LocalizedFunctionAlias {
        localized: "BOOGTAN2",
        canonical: "ATAN2",
        languages: &["nl"],
    },
    // MS: excel/functions/atanh-function
    LocalizedFunctionAlias {
        localized: "BOOGTANH",
        canonical: "ATANH",
        languages: &["nl"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "BOT.EQUIV",
        canonical: "TBILLEQ",
        languages: &["it"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "BOT.PREZZO",
        canonical: "TBILLPRICE",
        languages: &["it"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "BOT.REND",
        canonical: "TBILLYIELD",
        languages: &["it"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "BOŞLUKSAY",
        canonical: "COUNTBLANK",
        languages: &["tr"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "BRAK",
        canonical: "NA",
        languages: &["pl"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "BRTEILJAHRE",
        canonical: "YEARFRAC",
        languages: &["de"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "BRÅK",
        canonical: "DOLLARFR",
        languages: &["sv"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "BUDHODNOTA",
        canonical: "FV",
        languages: &["cs"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "BUGÜN",
        canonical: "TODAY",
        languages: &["tr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "BUL",
        canonical: "FIND",
        languages: &["tr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "BULB",
        canonical: "FINDB",
        languages: &["tr"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "BUSCAR",
        canonical: "LOOKUP",
        languages: &["es"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "BUSCARH",
        canonical: "HLOOKUP",
        languages: &["es"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "BW",
        canonical: "PV",
        languages: &["de"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "BYT.UT",
        canonical: "SUBSTITUTE",
        languages: &["sv"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "BYTT.UT",
        canonical: "SUBSTITUTE",
        languages: &["nb"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "BÉTA.ELOSZL",
        canonical: "BETA.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "BÉTA.ELOSZLÁS",
        canonical: "BETADIST",
        languages: &["hu"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "BÉTA.INVERZ",
        canonical: "BETA.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "BÖLÜM",
        canonical: "QUOTIENT",
        languages: &["tr"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "BÜYÜK",
        canonical: "LARGE",
        languages: &["tr"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "BÜYÜKHARF",
        canonical: "UPPER",
        languages: &["tr"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "BÜYÜME",
        canonical: "GROWTH",
        languages: &["tr"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "BİLGİ",
        canonical: "INFO",
        languages: &["tr"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "BİNOM.DAĞ",
        canonical: "BINOM.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "BİNOM.DAĞ.ARALIK",
        canonical: "BINOM.DIST.RANGE",
        languages: &["tr"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "BİNOM.TERS",
        canonical: "BINOM.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "BİNOMDAĞ",
        canonical: "BINOMDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "BİRLEŞTİR",
        canonical: "CONCATENATE",
        languages: &["tr"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "BİRİMMATRİS",
        canonical: "MUNIT",
        languages: &["tr"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "BİTSAĞAKAYDIR",
        canonical: "BITRSHIFT",
        languages: &["tr"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "BİTSOLAKAYDIR",
        canonical: "BITLSHIFT",
        languages: &["tr"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "BİTVE",
        canonical: "BITAND",
        languages: &["tr"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "BİTVEYA",
        canonical: "BITOR",
        languages: &["tr"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "BİTÖZELVEYA",
        canonical: "BITXOR",
        languages: &["tr"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "C.ABS",
        canonical: "IMABS",
        languages: &["nl"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "C.ARGUMENT",
        canonical: "IMARGUMENT",
        languages: &["nl"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "C.COS",
        canonical: "IMCOS",
        languages: &["nl"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "C.COSEC",
        canonical: "IMCSC",
        languages: &["nl"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "C.COSECH",
        canonical: "IMCSCH",
        languages: &["nl"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "C.COSH",
        canonical: "IMCOSH",
        languages: &["nl"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "C.COT",
        canonical: "IMCOT",
        languages: &["nl"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "C.EXP",
        canonical: "IMEXP",
        languages: &["nl"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "C.IM.DEEL",
        canonical: "IMAGINARY",
        languages: &["nl"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "C.LN",
        canonical: "IMLN",
        languages: &["nl"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "C.LOG10",
        canonical: "IMLOG10",
        languages: &["nl"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "C.LOG2",
        canonical: "IMLOG2",
        languages: &["nl"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "C.MACHT",
        canonical: "IMPOWER",
        languages: &["nl"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "C.PRODUCT",
        canonical: "IMPRODUCT",
        languages: &["nl"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "C.QUOTIENT",
        canonical: "IMDIV",
        languages: &["nl"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "C.REEEL.DEEL",
        canonical: "IMREAL",
        languages: &["nl"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "C.SEC",
        canonical: "IMSEC",
        languages: &["nl"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "C.SECH",
        canonical: "IMSECH",
        languages: &["nl"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "C.SIN",
        canonical: "IMSIN",
        languages: &["nl"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "C.SINH",
        canonical: "IMSINH",
        languages: &["nl"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "C.SOM",
        canonical: "IMSUM",
        languages: &["nl"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "C.TAN",
        canonical: "IMTAN",
        languages: &["nl"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "C.TOEGEVOEGD",
        canonical: "IMCONJUGATE",
        languages: &["nl"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "C.VERSCHIL",
        canonical: "IMSUB",
        languages: &["nl"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "C.WORTEL",
        canonical: "IMSQRT",
        languages: &["nl"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "CAMBIAR",
        canonical: "SWITCH",
        languages: &["es"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "CANTIDAD.RECIBIDA",
        canonical: "RECEIVED",
        languages: &["es"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "CAP.CUM",
        canonical: "CUMPRINC",
        languages: &["it"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "CAR",
        canonical: "CHAR",
        languages: &["fr"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "CARACT",
        canonical: "CHAR",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "CARACTER",
        canonical: "CHAR",
        languages: &["es"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "CARACTUNICODE",
        canonical: "UNICHAR",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "CARATT.UNI",
        canonical: "UNICHAR",
        languages: &["it"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "CARÁCT",
        canonical: "CHAR",
        languages: &["pt"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "CASUALE",
        canonical: "RAND",
        languages: &["it"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "CASUALE.TRA",
        canonical: "RANDBETWEEN",
        languages: &["it"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "CEL",
        canonical: "CELL",
        languages: &["nl"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "CELDA",
        canonical: "CELL",
        languages: &["es"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "CELLA",
        canonical: "CELL",
        languages: &["hu", "it"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "CELLE",
        canonical: "CELL",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "CELLULE",
        canonical: "CELL",
        languages: &["fr"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "CELÁ.ČÁST",
        canonical: "INT",
        languages: &["cs"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "CENA",
        canonical: "PRICE",
        languages: &["pl"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "CENA.BS",
        canonical: "TBILLPRICE",
        languages: &["pl"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "CENA.DYSK",
        canonical: "PRICEDISC",
        languages: &["pl"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "CENA.DZIES",
        canonical: "DOLLARDE",
        languages: &["pl"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "CENA.OST.OKR",
        canonical: "ODDLPRICE",
        languages: &["pl"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "CENA.PIERW.OKR",
        canonical: "ODDFPRICE",
        languages: &["pl"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "CENA.UŁAM",
        canonical: "DOLLARFR",
        languages: &["pl"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "CENA.WYKUP",
        canonical: "PRICEMAT",
        languages: &["pl"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "CENTILE",
        canonical: "PERCENTILE",
        languages: &["fr"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "CENTILE.EXCLURE",
        canonical: "PERCENTILE.EXC",
        languages: &["fr"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "CENTILE.INCLURE",
        canonical: "PERCENTILE.INC",
        languages: &["fr"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "CENTREE.REDUITE",
        canonical: "STANDARDIZE",
        languages: &["fr"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "CERCA",
        canonical: "LOOKUP",
        languages: &["it"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "CERCA.B",
        canonical: "SEARCHB",
        languages: &["it"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "CERCA.ORIZZ",
        canonical: "HLOOKUP",
        languages: &["it"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "CERCA.VERT",
        canonical: "VLOOKUP",
        languages: &["it"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "CHERCHE",
        canonical: "SEARCH",
        languages: &["fr"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "CHERCHERB",
        canonical: "SEARCHB",
        languages: &["fr"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "CHI.KWADRAAT",
        canonical: "CHIDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "CHI.KWADRAAT.INV",
        canonical: "CHIINV",
        languages: &["nl"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "CHI.TEST",
        canonical: "CHISQ.TEST",
        languages: &["pl"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "CHI.TOETS",
        canonical: "CHITEST",
        languages: &["nl"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "CHI2.FORD.RT",
        canonical: "CHISQ.DIST.RT",
        languages: &["da"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "CHI2.FORDELING",
        canonical: "CHISQ.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "CHI2.FÖRD",
        canonical: "CHISQ.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "CHI2.FÖRD.RT",
        canonical: "CHISQ.DIST.RT",
        languages: &["sv"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "CHI2.INV",
        canonical: "CHISQ.INV",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "CHI2.INV.RT",
        canonical: "CHISQ.INV.RT",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "CHI2.TEST",
        canonical: "CHISQ.TEST",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "CHI2INV",
        canonical: "CHIINV",
        languages: &["sv"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "CHI2TEST",
        canonical: "CHITEST",
        languages: &["sv"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "CHIFFRE.ARABE",
        canonical: "ARABIC",
        languages: &["fr"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "CHIFORDELING",
        canonical: "CHIDIST",
        languages: &["da"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "CHIJAKAUMA",
        canonical: "CHIDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "CHIJAKAUMA.KÄÄNT",
        canonical: "CHIINV",
        languages: &["fi"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "CHIKW.INV",
        canonical: "CHISQ.INV",
        languages: &["nl"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "CHIKW.INV.RECHTS",
        canonical: "CHISQ.INV.RT",
        languages: &["nl"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "CHIKW.TEST",
        canonical: "CHISQ.TEST",
        languages: &["nl"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "CHIKW.VERD",
        canonical: "CHISQ.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "CHIKW.VERD.RECHTS",
        canonical: "CHISQ.DIST.RT",
        languages: &["nl"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "CHINELIÖ.JAKAUMA",
        canonical: "CHISQ.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "CHINELIÖ.JAKAUMA.OH",
        canonical: "CHISQ.DIST.RT",
        languages: &["fi"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "CHINELIÖ.KÄÄNT",
        canonical: "CHISQ.INV",
        languages: &["fi"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "CHINELIÖ.KÄÄNT.OH",
        canonical: "CHISQ.INV.RT",
        languages: &["fi"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "CHINELIÖ.TESTI",
        canonical: "CHISQ.TEST",
        languages: &["fi"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "CHIQU.INV",
        canonical: "CHISQ.INV",
        languages: &["de"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "CHIQU.INV.RE",
        canonical: "CHISQ.INV.RT",
        languages: &["de"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "CHIQU.TEST",
        canonical: "CHISQ.TEST",
        languages: &["de"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "CHIQU.VERT",
        canonical: "CHISQ.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "CHIQU.VERT.RE",
        canonical: "CHISQ.DIST.RT",
        languages: &["de"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "CHITESTI",
        canonical: "CHITEST",
        languages: &["fi"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "CHIVERT",
        canonical: "CHIDIST",
        languages: &["de"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "CHOISIR",
        canonical: "CHOOSE",
        languages: &["fr"],
    },
    // MS: excel/functions/choosecols-function
    LocalizedFunctionAlias {
        localized: "CHOISIRCOLS",
        canonical: "CHOOSECOLS",
        languages: &["fr"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "CHYBA.TYP",
        canonical: "ERROR.TYPE",
        languages: &["cs"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "CNUM",
        canonical: "VALUE",
        languages: &["fr"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "COCIENTE",
        canonical: "QUOTIENT",
        languages: &["es"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "CODICE",
        canonical: "CODE",
        languages: &["it"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "CODICE.CARATT",
        canonical: "CHAR",
        languages: &["it"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "CODIFICA.URL",
        canonical: "ENCODEURL",
        languages: &["it"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "CODIFICAÇÃOURL",
        canonical: "ENCODEURL",
        languages: &["pt"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "CODIFURL",
        canonical: "ENCODEURL",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "CODIGO",
        canonical: "CODE",
        languages: &["es"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "COEF.DE.CORREL",
        canonical: "CORREL",
        languages: &["es"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "COEFFICIENT.ASYMETRIE",
        canonical: "SKEW",
        languages: &["fr"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "COEFFICIENT.ASYMETRIE.P",
        canonical: "SKEW.P",
        languages: &["fr"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "COEFFICIENT.CORRELATION",
        canonical: "CORREL",
        languages: &["fr"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "COEFFICIENT.DETERMINATION",
        canonical: "RSQ",
        languages: &["fr"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "COEFICIENTE.ASIMETRIA",
        canonical: "SKEW",
        languages: &["es"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "COEFICIENTE.ASIMETRIA.P",
        canonical: "SKEW.P",
        languages: &["es"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "COEFICIENTE.R2",
        canonical: "RSQ",
        languages: &["es"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "COINCIDIR",
        canonical: "MATCH",
        languages: &["es"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "COL",
        canonical: "COLUMN",
        languages: &["pt"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "COLLEG.IPERTESTUALE",
        canonical: "HYPERLINK",
        languages: &["it"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "COLONNE",
        canonical: "COLUMN",
        languages: &["fr"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "COLONNE",
        canonical: "COLUMNS",
        languages: &["it"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "COLONNES",
        canonical: "COLUMNS",
        languages: &["fr"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "COLS",
        canonical: "COLUMNS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "COLUMNA",
        canonical: "COLUMN",
        languages: &["es"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "COLUMNAS",
        canonical: "COLUMNS",
        languages: &["es"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "COLUNA",
        canonical: "COLUMN",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "COMBIN.A",
        canonical: "COMBINA",
        languages: &["nl"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "COMBIN.R",
        canonical: "COMBINA",
        languages: &["pt"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "COMBINAT",
        canonical: "COMBIN",
        languages: &["es"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "COMBINATIES",
        canonical: "COMBIN",
        languages: &["nl"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "COMBINAZIONE",
        canonical: "COMBIN",
        languages: &["it"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "COMBINAZIONE.VALORI",
        canonical: "COMBINA",
        languages: &["it"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "COMP.ARGOMENTO",
        canonical: "IMARGUMENT",
        languages: &["it"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "COMP.CONIUGATO",
        canonical: "IMCONJUGATE",
        languages: &["it"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "COMP.COS",
        canonical: "IMCOS",
        languages: &["it"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "COMP.COSH",
        canonical: "IMCOSH",
        languages: &["it"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "COMP.COT",
        canonical: "IMCOT",
        languages: &["it"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "COMP.CSC",
        canonical: "IMCSC",
        languages: &["it"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "COMP.CSCH",
        canonical: "IMCSCH",
        languages: &["it"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "COMP.DIFF",
        canonical: "IMSUB",
        languages: &["it"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "COMP.DIV",
        canonical: "IMDIV",
        languages: &["it"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "COMP.EXP",
        canonical: "IMEXP",
        languages: &["it"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "COMP.IMMAGINARIO",
        canonical: "IMAGINARY",
        languages: &["it"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "COMP.LN",
        canonical: "IMLN",
        languages: &["it"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "COMP.LOG10",
        canonical: "IMLOG10",
        languages: &["it"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "COMP.LOG2",
        canonical: "IMLOG2",
        languages: &["it"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "COMP.MODULO",
        canonical: "IMABS",
        languages: &["it"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "COMP.PARTE.REALE",
        canonical: "IMREAL",
        languages: &["it"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "COMP.POTENZA",
        canonical: "IMPOWER",
        languages: &["it"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "COMP.PRODOTTO",
        canonical: "IMPRODUCT",
        languages: &["it"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "COMP.RADQ",
        canonical: "IMSQRT",
        languages: &["it"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "COMP.SEC",
        canonical: "IMSEC",
        languages: &["it"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "COMP.SECH",
        canonical: "IMSECH",
        languages: &["it"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "COMP.SEN",
        canonical: "IMSIN",
        languages: &["it"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "COMP.SENH",
        canonical: "IMSINH",
        languages: &["it"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "COMP.SOMMA",
        canonical: "IMSUM",
        languages: &["it"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "COMP.TAN",
        canonical: "IMTAN",
        languages: &["it"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "COMPACTAR",
        canonical: "TRIM",
        languages: &["pt"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "COMPLEJO",
        canonical: "COMPLEX",
        languages: &["es"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "COMPLESSO",
        canonical: "COMPLEX",
        languages: &["it"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE",
        canonical: "COMPLEX",
        languages: &["fr"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.ARGUMENT",
        canonical: "IMARGUMENT",
        languages: &["fr"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.CONJUGUE",
        canonical: "IMCONJUGATE",
        languages: &["fr"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.COS",
        canonical: "IMCOS",
        languages: &["fr"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.COSH",
        canonical: "IMCOSH",
        languages: &["fr"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.COT",
        canonical: "IMCOT",
        languages: &["fr"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.CSC",
        canonical: "IMCSC",
        languages: &["fr"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.CSCH",
        canonical: "IMCSCH",
        languages: &["fr"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.DIFFERENCE",
        canonical: "IMSUB",
        languages: &["fr"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.DIV",
        canonical: "IMDIV",
        languages: &["fr"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.EXP",
        canonical: "IMEXP",
        languages: &["fr"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.IMAGINAIRE",
        canonical: "IMAGINARY",
        languages: &["fr"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.LN",
        canonical: "IMLN",
        languages: &["fr"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.LOG10",
        canonical: "IMLOG10",
        languages: &["fr"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.LOG2",
        canonical: "IMLOG2",
        languages: &["fr"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.MODULE",
        canonical: "IMABS",
        languages: &["fr"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.PRODUIT",
        canonical: "IMPRODUCT",
        languages: &["fr"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.PUISSANCE",
        canonical: "IMPOWER",
        languages: &["fr"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.RACINE",
        canonical: "IMSQRT",
        languages: &["fr"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.REEL",
        canonical: "IMREAL",
        languages: &["fr"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.SEC",
        canonical: "IMSEC",
        languages: &["fr"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.SECH",
        canonical: "IMSECH",
        languages: &["fr"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.SIN",
        canonical: "IMSIN",
        languages: &["fr"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.SINH",
        canonical: "IMSINH",
        languages: &["fr"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.SOMME",
        canonical: "IMSUM",
        languages: &["fr"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "COMPLEXE.TAN",
        canonical: "IMTAN",
        languages: &["fr"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "COMPLEXO",
        canonical: "COMPLEX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "CONCATENA",
        canonical: "CONCATENATE",
        languages: &["it"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "CONCATENAR",
        canonical: "CONCATENATE",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "CONCATENER",
        canonical: "CONCATENATE",
        languages: &["fr"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "CONFIDENZA",
        canonical: "CONFIDENCE",
        languages: &["it"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "CONFIDENZA.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["it"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "CONFIDENZA.T",
        canonical: "CONFIDENCE.T",
        languages: &["it"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "CONFRONTA",
        canonical: "MATCH",
        languages: &["it"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "CONJUNTOCUBO",
        canonical: "CUBESET",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "CONSULTAV",
        canonical: "VLOOKUP",
        languages: &["es"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "CONT.NÚM",
        canonical: "COUNT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "CONT.SES",
        canonical: "COUNTIFS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "CONT.VALORES",
        canonical: "COUNTA",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "CONTA.NUMERI",
        canonical: "COUNT",
        languages: &["it"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "CONTA.PIÙ.SE",
        canonical: "COUNTIFS",
        languages: &["it"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "CONTA.SET.CUBO",
        canonical: "CUBESETCOUNT",
        languages: &["it"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "CONTA.VALORI",
        canonical: "COUNTA",
        languages: &["it"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "CONTA.VUOTE",
        canonical: "COUNTBLANK",
        languages: &["it"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "CONTAGEMCONJUNTOCUBO",
        canonical: "CUBESETCOUNT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "CONTAR",
        canonical: "COUNT",
        languages: &["es", "pt"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "CONTAR.BLANCO",
        canonical: "COUNTBLANK",
        languages: &["es"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "CONTAR.SE.S",
        canonical: "COUNTIFS",
        languages: &["pt"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "CONTAR.SI.CONJUNTO",
        canonical: "COUNTIFS",
        languages: &["es"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "CONTAR.VAL",
        canonical: "COUNTA",
        languages: &["pt"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "CONTAR.VAZIO",
        canonical: "COUNTBLANK",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "CONTARA",
        canonical: "COUNTA",
        languages: &["es"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "CONTARCONJUNTOCUBO",
        canonical: "CUBESETCOUNT",
        languages: &["pt"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "CONV.DECIMAL",
        canonical: "DECIMAL",
        languages: &["es"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "CONVERTER",
        canonical: "CONVERT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "CONVERTEREN",
        canonical: "CONVERT",
        languages: &["nl"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "CONVERTI",
        canonical: "CONVERT",
        languages: &["it"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "CONVERTIR",
        canonical: "CONVERT",
        languages: &["es"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "CORRELATIE",
        canonical: "CORREL",
        languages: &["nl"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "CORRELAZIONE",
        canonical: "CORREL",
        languages: &["it"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "CORRESP",
        canonical: "MATCH",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "COS.LICZBY.ZESP",
        canonical: "IMCOS",
        languages: &["pl"],
    },
    // MS: excel/functions/csc-function
    LocalizedFunctionAlias {
        localized: "COSEC",
        canonical: "CSC",
        languages: &["de", "nl", "pt-BR"],
    },
    // MS: excel/functions/csch-function
    LocalizedFunctionAlias {
        localized: "COSECH",
        canonical: "CSCH",
        languages: &["nl", "pt-BR"],
    },
    // MS: excel/functions/csch-function
    LocalizedFunctionAlias {
        localized: "COSECHYP",
        canonical: "CSCH",
        languages: &["de"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "COSH.LICZBY.ZESP",
        canonical: "IMCOSH",
        languages: &["pl"],
    },
    // MS: excel/functions/cosh-function
    LocalizedFunctionAlias {
        localized: "COSHYP",
        canonical: "COSH",
        languages: &["de"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "COT.LICZBY.ZESP",
        canonical: "IMCOT",
        languages: &["pl"],
    },
    // MS: excel/functions/coth-function
    LocalizedFunctionAlias {
        localized: "COTHYP",
        canonical: "COTH",
        languages: &["de"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "COUP.AANTAL",
        canonical: "COUPNUM",
        languages: &["nl"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "COUP.DAGEN",
        canonical: "COUPDAYS",
        languages: &["nl"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "COUP.DAGEN.BB",
        canonical: "COUPDAYBS",
        languages: &["nl"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "COUP.DAGEN.VV",
        canonical: "COUPDAYSNC",
        languages: &["nl"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "COUP.DATUM.NB",
        canonical: "COUPNCD",
        languages: &["nl"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "COUP.DATUM.VB",
        canonical: "COUPPCD",
        languages: &["nl"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "COVARIANCE",
        canonical: "COVAR",
        languages: &["fr"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "COVARIANCE.PEARSON",
        canonical: "COVARIANCE.P",
        languages: &["fr"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "COVARIANCE.STANDARD",
        canonical: "COVARIANCE.S",
        languages: &["fr"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "COVARIANTIE",
        canonical: "COVAR",
        languages: &["nl"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "COVARIANTIE.P",
        canonical: "COVARIANCE.P",
        languages: &["nl"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "COVARIANTIE.S",
        canonical: "COVARIANCE.S",
        languages: &["nl"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "COVARIANZA",
        canonical: "COVAR",
        languages: &["it"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "COVARIANZA.C",
        canonical: "COVARIANCE.S",
        languages: &["it"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "COVARIANZA.M",
        canonical: "COVARIANCE.S",
        languages: &["es"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "COVARIANZA.P",
        canonical: "COVARIANCE.P",
        languages: &["es", "it"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "COVARIAÇÃO.P",
        canonical: "COVARIANCE.P",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "COVARIAÇÃO.S",
        canonical: "COVARIANCE.S",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "COVARIÂNCIA.P",
        canonical: "COVARIANCE.P",
        languages: &["pt"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "COVARIÂNCIA.S",
        canonical: "COVARIANCE.S",
        languages: &["pt"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "CRECIMIENTO",
        canonical: "GROWTH",
        languages: &["es"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "CRESCIMENTO",
        canonical: "GROWTH",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "CRESCITA",
        canonical: "GROWTH",
        languages: &["it"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "CRIT.BINOM",
        canonical: "CRITBINOM",
        languages: &["it", "nl", "pt", "pt-BR"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "CRITERE.LOI.BINOMIALE",
        canonical: "CRITBINOM",
        languages: &["fr"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "CROISSANCE",
        canonical: "GROWTH",
        languages: &["fr"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "CSC.LICZBY.ZESP",
        canonical: "IMCSC",
        languages: &["pl"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "CSCH.LICZBY.ZESP",
        canonical: "IMCSCH",
        languages: &["pl"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "CSERE",
        canonical: "REPLACE",
        languages: &["hu"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "CSERE2",
        canonical: "REPLACEB",
        languages: &["hu"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "CSONK",
        canonical: "TRUNC",
        languages: &["hu"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "CSÚCSOSSÁG",
        canonical: "KURT",
        languages: &["hu"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "CTXT",
        canonical: "FIXED",
        languages: &["fr"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "CUARTIL",
        canonical: "QUARTILE",
        languages: &["es"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "CUARTIL.EXC",
        canonical: "QUARTILE.EXC",
        languages: &["es"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "CUARTIL.INC",
        canonical: "QUARTILE.INC",
        languages: &["es"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "CUBEELEMENT",
        canonical: "CUBEMEMBER",
        languages: &["de"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "CUBEELEMENTEIGENSCHAFT",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["de"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "CUBEKPIELEMENT",
        canonical: "CUBEKPIMEMBER",
        languages: &["de"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "CUBEMENGE",
        canonical: "CUBESET",
        languages: &["de"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "CUBEMENGENANZAHL",
        canonical: "CUBESETCOUNT",
        languages: &["de"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "CUBERANGELEMENT",
        canonical: "CUBERANKEDMEMBER",
        languages: &["de"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "CUBEWERT",
        canonical: "CUBEVALUE",
        languages: &["de"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "CUM.HOOFDSOM",
        canonical: "CUMPRINC",
        languages: &["nl"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "CUM.RENTE",
        canonical: "CUMIPMT",
        languages: &["nl"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "CUMUL.INTER",
        canonical: "CUMIPMT",
        languages: &["fr"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "CUMUL.PRINCPER",
        canonical: "CUMPRINC",
        languages: &["fr"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "CUPDATAANT",
        canonical: "COUPPCD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "CUPDATAPRÓX",
        canonical: "COUPNCD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "CUPDIAS",
        canonical: "COUPDAYS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "CUPDIASINLIQ",
        canonical: "COUPDAYBS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "CUPDIASPRÓX",
        canonical: "COUPDAYSNC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "CUPNÚM",
        canonical: "COUPNUM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "CUPON.DIAS",
        canonical: "COUPDAYS",
        languages: &["es"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "CUPON.DIAS.L1",
        canonical: "COUPDAYBS",
        languages: &["es"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "CUPON.DIAS.L2",
        canonical: "COUPDAYSNC",
        languages: &["es"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "CUPON.FECHA.L1",
        canonical: "COUPPCD",
        languages: &["es"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "CUPON.FECHA.L2",
        canonical: "COUPNCD",
        languages: &["es"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "CUPON.NUM",
        canonical: "COUPNUM",
        languages: &["es"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "CURT",
        canonical: "KURT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "CURTOSI",
        canonical: "KURT",
        languages: &["it"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "CURTOSIS",
        canonical: "KURT",
        languages: &["es"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "CZ.CAŁK.DZIELENIA",
        canonical: "QUOTIENT",
        languages: &["pl"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "CZ.RZECZ.LICZBY.ZESP",
        canonical: "IMREAL",
        languages: &["pl"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "CZ.UROJ.LICZBY.ZESP",
        canonical: "IMAGINARY",
        languages: &["pl"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "CZAS",
        canonical: "TIME",
        languages: &["pl"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "CZAS.WARTOŚĆ",
        canonical: "TIMEVALUE",
        languages: &["pl"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "CZY.FORMUŁA",
        canonical: "ISFORMULA",
        languages: &["pl"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "CZY.NIEPARZYSTE",
        canonical: "ISODD",
        languages: &["pl"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "CZY.PARZYSTE",
        canonical: "ISEVEN",
        languages: &["pl"],
    },
    // MS: excel/functions/delta-function
    LocalizedFunctionAlias {
        localized: "CZY.RÓWNE",
        canonical: "DELTA",
        languages: &["pl"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "CZĘSTOŚĆ",
        canonical: "FREQUENCY",
        languages: &["pl"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "CZĘŚĆ.ROKU",
        canonical: "YEARFRAC",
        languages: &["pl"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "CÉL",
        canonical: "CELL",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "CÍM",
        canonical: "ADDRESS",
        languages: &["hu"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "CÓDIGO",
        canonical: "CODE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "DA",
        canonical: "SLN",
        languages: &["tr"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "DAB",
        canonical: "VDB",
        languages: &["tr"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "DAG",
        canonical: "DAY",
        languages: &["da", "nb", "nl"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "DAG.ETTER",
        canonical: "EDATE",
        languages: &["nb"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "DAGAR",
        canonical: "DAYS",
        languages: &["sv"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "DAGE",
        canonical: "DAYS",
        languages: &["da"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "DAGE360",
        canonical: "DAYS360",
        languages: &["da"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "DAGEN",
        canonical: "DAYS",
        languages: &["nl"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "DAGEN360",
        canonical: "DAYS360",
        languages: &["nl"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "DAGER",
        canonical: "DAYS",
        languages: &["nb"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "DAGER360",
        canonical: "DAYS360",
        languages: &["nb"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "DAKİKA",
        canonical: "MINUTE",
        languages: &["tr"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "DAMGA",
        canonical: "CHAR",
        languages: &["tr"],
    },
    // MS: excel/functions/rtd-function
    LocalizedFunctionAlias {
        localized: "DANE.CZASU.RZECZ",
        canonical: "RTD",
        languages: &["pl"],
    },
    // MS: excel/functions/torow-function
    LocalizedFunctionAlias {
        localized: "DANSLIGNE",
        canonical: "TOROW",
        languages: &["fr"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "DANTAL",
        canonical: "DCOUNT",
        languages: &["sv"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "DANTALL",
        canonical: "DCOUNT",
        languages: &["nb"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "DANTALLA",
        canonical: "DCOUNTA",
        languages: &["nb"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "DANTALV",
        canonical: "DCOUNTA",
        languages: &["sv"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "DARAB",
        canonical: "COUNT",
        languages: &["hu"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "DARAB2",
        canonical: "COUNTA",
        languages: &["hu"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "DARABHATÖBB",
        canonical: "COUNTIFS",
        languages: &["hu"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "DARABÜRES",
        canonical: "COUNTBLANK",
        languages: &["hu"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "DATA",
        canonical: "DATE",
        languages: &["it", "pl", "pt", "pt-BR"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "DATA.CED.PREC",
        canonical: "COUPPCD",
        languages: &["it"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "DATA.CED.SUCC",
        canonical: "COUPNCD",
        languages: &["it"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DATA.DIFF",
        canonical: "DATEDIF",
        languages: &["it"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "DATA.MESE",
        canonical: "EDATE",
        languages: &["it"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DATA.RÓŻNICA",
        canonical: "DATEDIF",
        languages: &["pl"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATA.VALOR",
        canonical: "DATEVALUE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATA.VALORE",
        canonical: "DATEVALUE",
        languages: &["it"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATA.WARTOŚĆ",
        canonical: "DATEVALUE",
        languages: &["pl"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DATAD.SE",
        canonical: "DATEDIF",
        languages: &["pt"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DATADIF",
        canonical: "DATEDIF",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "DATAM",
        canonical: "EDATE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "DATE.COUPON.PREC",
        canonical: "COUPPCD",
        languages: &["fr"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "DATE.COUPON.SUIV",
        canonical: "COUPNCD",
        languages: &["fr"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATEVAL",
        canonical: "DATEVALUE",
        languages: &["fr"],
    },
    // MS: excel/functions/rtd-function
    LocalizedFunctionAlias {
        localized: "DATITEMPOREALE",
        canonical: "RTD",
        languages: &["it"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "DATO",
        canonical: "DATE",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DATO.FORSKEL",
        canonical: "DATEDIF",
        languages: &["da"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DATODIFF",
        canonical: "DATEDIF",
        languages: &["nb"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATOVERDI",
        canonical: "DATEVALUE",
        languages: &["nb"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATOVÆRDI",
        canonical: "DATEVALUE",
        languages: &["da"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "DATUM",
        canonical: "DATE",
        languages: &["cs", "de", "nl", "sv"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATUMHODN",
        canonical: "DATEVALUE",
        languages: &["cs"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DATUMVERSCHIL",
        canonical: "DATEDIF",
        languages: &["nl"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATUMVÄRDE",
        canonical: "DATEVALUE",
        languages: &["sv"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATUMWAARDE",
        canonical: "DATEVALUE",
        languages: &["nl"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DATWERT",
        canonical: "DATEVALUE",
        languages: &["de"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "DAVSKR",
        canonical: "DB",
        languages: &["nb"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "DB.CONTA.NUMERI",
        canonical: "DCOUNT",
        languages: &["it"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "DB.CONTA.VALORI",
        canonical: "DCOUNTA",
        languages: &["it"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "DB.DEV.ST",
        canonical: "DSTDEV",
        languages: &["it"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "DB.DEV.ST.POP",
        canonical: "DSTDEVP",
        languages: &["it"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "DB.MAX",
        canonical: "DMAX",
        languages: &["it"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "DB.MEDIA",
        canonical: "DAVERAGE",
        languages: &["it"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "DB.MIN",
        canonical: "DMIN",
        languages: &["it"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "DB.PRODOTTO",
        canonical: "DPRODUCT",
        languages: &["it"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "DB.SOMMA",
        canonical: "DSUM",
        languages: &["it"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "DB.VALORI",
        canonical: "DGET",
        languages: &["it"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "DB.VAR",
        canonical: "DVAR",
        languages: &["it"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "DB.VAR.POP",
        canonical: "DVARP",
        languages: &["it"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "DBAANTAL",
        canonical: "DCOUNT",
        languages: &["nl"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "DBAANTALALC",
        canonical: "DCOUNTA",
        languages: &["nl"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "DBANZAHL",
        canonical: "DCOUNT",
        languages: &["de"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "DBANZAHL2",
        canonical: "DCOUNTA",
        languages: &["de"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "DBAUSZUG",
        canonical: "DGET",
        languages: &["de"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "DBGEMIDDELDE",
        canonical: "DAVERAGE",
        languages: &["nl"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "DBLEZEN",
        canonical: "DGET",
        languages: &["nl"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "DBMAX",
        canonical: "DMAX",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "DBMIN",
        canonical: "DMIN",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "DBMITTELWERT",
        canonical: "DAVERAGE",
        languages: &["de"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "DBPRODUCT",
        canonical: "DPRODUCT",
        languages: &["nl"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "DBPRODUKT",
        canonical: "DPRODUCT",
        languages: &["de"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "DBSOM",
        canonical: "DSUM",
        languages: &["nl"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "DBSTDABW",
        canonical: "DSTDEV",
        languages: &["de"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "DBSTDABWN",
        canonical: "DSTDEVP",
        languages: &["de"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "DBSTDEV",
        canonical: "DSTDEV",
        languages: &["nl"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "DBSTDEVP",
        canonical: "DSTDEVP",
        languages: &["nl"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "DBSUMME",
        canonical: "DSUM",
        languages: &["de"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "DBVAR",
        canonical: "DVAR",
        languages: &["nl"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "DBVARIANZ",
        canonical: "DVAR",
        languages: &["de"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "DBVARIANZEN",
        canonical: "DVARP",
        languages: &["de"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "DBVARP",
        canonical: "DVARP",
        languages: &["nl"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DEC.A.BIN",
        canonical: "DEC2BIN",
        languages: &["es"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DEC.A.HEX",
        canonical: "DEC2HEX",
        languages: &["es"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DEC.A.OCT",
        canonical: "DEC2OCT",
        languages: &["es"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DEC.BIN",
        canonical: "DEC2BIN",
        languages: &["hu"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DEC.HEX",
        canonical: "DEC2HEX",
        languages: &["hu"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DEC.N.BIN",
        canonical: "DEC2BIN",
        languages: &["nl"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DEC.N.HEX",
        canonical: "DEC2HEX",
        languages: &["nl"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DEC.N.OCT",
        canonical: "DEC2OCT",
        languages: &["nl"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DEC.OKT",
        canonical: "DEC2OCT",
        languages: &["hu"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DEC.TIL.BIN",
        canonical: "DEC2BIN",
        languages: &["da"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DEC.TIL.HEX",
        canonical: "DEC2HEX",
        languages: &["da"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DEC.TIL.OKT",
        canonical: "DEC2OCT",
        languages: &["da"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DEC.TILL.BIN",
        canonical: "DEC2BIN",
        languages: &["sv"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DEC.TILL.HEX",
        canonical: "DEC2HEX",
        languages: &["sv"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DEC.TILL.OKT",
        canonical: "DEC2OCT",
        languages: &["sv"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DECABIN",
        canonical: "DEC2BIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DECAHEX",
        canonical: "DEC2HEX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "DECALER",
        canonical: "OFFSET",
        languages: &["fr"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DECAOCT",
        canonical: "DEC2OCT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DECBIN",
        canonical: "DEC2BIN",
        languages: &["fr"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DECHEX",
        canonical: "DEC2HEX",
        languages: &["fr"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "DECIMAAL",
        canonical: "DECIMAL",
        languages: &["nl"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "DECIMALE",
        canonical: "DECIMAL",
        languages: &["it"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DECIMALE.BINARIO",
        canonical: "DEC2BIN",
        languages: &["it"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DECIMALE.HEX",
        canonical: "DEC2HEX",
        languages: &["it"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DECIMALE.OCT",
        canonical: "DEC2OCT",
        languages: &["it"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "DECLIVE",
        canonical: "SLOPE",
        languages: &["pt"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DECOCT",
        canonical: "DEC2OCT",
        languages: &["fr"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "DECTAL",
        canonical: "DOLLARDE",
        languages: &["sv"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "DEEL",
        canonical: "MID",
        languages: &["nl"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "DEELB",
        canonical: "MIDB",
        languages: &["nl"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "DEGAVSKR",
        canonical: "DDB",
        languages: &["sv"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "DEGRAU",
        canonical: "GESTEP",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "DEGRAVS",
        canonical: "DDB",
        languages: &["nb"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "DEGRES",
        canonical: "DEGREES",
        languages: &["fr"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "DELSUM",
        canonical: "SUBTOTAL",
        languages: &["nb"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "DELSUMMA",
        canonical: "SUBTOTAL",
        languages: &["sv"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "DEN",
        canonical: "DAY",
        languages: &["cs"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "DENTÝDNE",
        canonical: "WEEKDAY",
        languages: &["cs"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "DERECE",
        canonical: "DEGREES",
        languages: &["tr"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "DERECELİKÜPÜYESİ",
        canonical: "CUBERANKEDMEMBER",
        languages: &["tr"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DERECHA",
        canonical: "RIGHT",
        languages: &["es"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DERECHAB",
        canonical: "RIGHTB",
        languages: &["es"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DESBIN",
        canonical: "DEC2BIN",
        languages: &["fi"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "DESC",
        canonical: "DISC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DESHEKSA",
        canonical: "DEC2HEX",
        languages: &["fi"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "DESIMAALI",
        canonical: "DECIMAL",
        languages: &["fi"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "DESIMAL",
        canonical: "DECIMAL",
        languages: &["nb"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "DESLOC",
        canonical: "OFFSET",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "DESLOCAMENTO",
        canonical: "OFFSET",
        languages: &["pt"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "DESLOCDIRBIT",
        canonical: "BITRSHIFT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "DESLOCESQBIT",
        canonical: "BITLSHIFT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DESOKT",
        canonical: "DEC2OCT",
        languages: &["fi"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "DESREF",
        canonical: "OFFSET",
        languages: &["es"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DESTILBIN",
        canonical: "DEC2BIN",
        languages: &["nb"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DESTILHEKS",
        canonical: "DEC2HEX",
        languages: &["nb"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DESTILOKT",
        canonical: "DEC2OCT",
        languages: &["nb"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DESTRA",
        canonical: "RIGHT",
        languages: &["it"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DESTRA.B",
        canonical: "RIGHTB",
        languages: &["it"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "DESV.MÉDIO",
        canonical: "AVEDEV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "DESVEST",
        canonical: "STDEV",
        languages: &["es"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "DESVEST.M",
        canonical: "STDEV.S",
        languages: &["es"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "DESVEST.P",
        canonical: "STDEV.P",
        languages: &["es"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "DESVESTA",
        canonical: "STDEVA",
        languages: &["es"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "DESVESTP",
        canonical: "STDEVP",
        languages: &["es"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "DESVESTPA",
        canonical: "STDEVPA",
        languages: &["es"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "DESVIA2",
        canonical: "DEVSQ",
        languages: &["es"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "DESVPAD",
        canonical: "STDEV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "DESVPAD.A",
        canonical: "STDEV.S",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "DESVPAD.P",
        canonical: "STDEV.P",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "DESVPAD.S",
        canonical: "STDEV.S",
        languages: &["pt"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "DESVPADA",
        canonical: "STDEVA",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "DESVPADP",
        canonical: "STDEVP",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "DESVPADPA",
        canonical: "STDEVPA",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "DESVPROM",
        canonical: "AVEDEV",
        languages: &["es"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "DESVQ",
        canonical: "DEVSQ",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "DETERMAT",
        canonical: "MDETERM",
        languages: &["fr"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "DETERMINANT",
        canonical: "MDETERM",
        languages: &["cs"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "DETERMINANTMAT",
        canonical: "MDETERM",
        languages: &["nl"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "DETERMİNANT",
        canonical: "MDETERM",
        languages: &["tr"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "DEV.KWAD",
        canonical: "DEVSQ",
        languages: &["nl"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "DEV.Q",
        canonical: "DEVSQ",
        languages: &["it"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "DEV.ST",
        canonical: "STDEV",
        languages: &["it"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "DEV.ST.C",
        canonical: "STDEV.S",
        languages: &["it"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "DEV.ST.P",
        canonical: "STDEV.P",
        languages: &["it"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "DEV.ST.POP",
        canonical: "STDEVP",
        languages: &["it"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "DEV.ST.POP.VALORI",
        canonical: "STDEVPA",
        languages: &["it"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "DEV.ST.VALORI",
        canonical: "STDEVA",
        languages: &["it"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "DEVISE",
        canonical: "DOLLAR",
        languages: &["fr"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "DEVOLVERTAXAJUROS",
        canonical: "RRI",
        languages: &["pt"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "DEVRESEL_ÖDEME",
        canonical: "PMT",
        languages: &["tr"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "DEVRİK_DÖNÜŞÜM",
        canonical: "TRANSPOSE",
        languages: &["tr"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "DEZIMAL",
        canonical: "DECIMAL",
        languages: &["de"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DEZINBIN",
        canonical: "DEC2BIN",
        languages: &["de"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DEZINHEX",
        canonical: "DEC2HEX",
        languages: &["de"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DEZINOKT",
        canonical: "DEC2OCT",
        languages: &["de"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "DEĞER",
        canonical: "PRICE",
        languages: &["tr"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "DEĞERMETİN",
        canonical: "VALUETOTEXT",
        languages: &["tr"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "DEĞERVADE",
        canonical: "PRICEMAT",
        languages: &["tr"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "DEĞERİND",
        canonical: "PRICEDISC",
        languages: &["tr"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "DEĞİL",
        canonical: "NOT",
        languages: &["tr"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "DEĞİŞTİR",
        canonical: "REPLACE",
        languages: &["tr"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "DEĞİŞTİRB",
        canonical: "REPLACEB",
        languages: &["tr"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "DGJENNOMSNITT",
        canonical: "DAVERAGE",
        languages: &["nb"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "DHENT",
        canonical: "DGET",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "DHÄMTA",
        canonical: "DGET",
        languages: &["sv"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "DIA",
        canonical: "DAY",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "DIA",
        canonical: "SYD",
        languages: &["de"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "DIA.DA.SEMANA",
        canonical: "WEEKDAY",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "DIA.LAB",
        canonical: "WORKDAY",
        languages: &["es"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "DIA.LAB.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["es"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "DIA.SEMANA",
        canonical: "WEEKDAY",
        languages: &["pt"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "DIAS",
        canonical: "DAYS",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "DIAS.LAB",
        canonical: "NETWORKDAYS",
        languages: &["es"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "DIAS.LAB.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["es"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "DIAS360",
        canonical: "DAYS360",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "DIASEM",
        canonical: "WEEKDAY",
        languages: &["es"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "DIATRABALHO",
        canonical: "WORKDAY",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "DIATRABALHO.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "DIATRABALHOTOTAL",
        canonical: "NETWORKDAYS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "DIATRABALHOTOTAL.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "DIRECCION",
        canonical: "ADDRESS",
        languages: &["es"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DIREITA",
        canonical: "RIGHT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DIREITAB",
        canonical: "RIGHTB",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "DISAGIO",
        canonical: "DISC",
        languages: &["de"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "DISCONTO",
        canonical: "DISC",
        languages: &["nl"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "DISK",
        canonical: "DISC",
        languages: &["sv"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "DISKONTERT",
        canonical: "DISC",
        languages: &["nb"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "DISKONTO",
        canonical: "DISC",
        languages: &["da"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "DISKONTTOKORKO",
        canonical: "DISC",
        languages: &["fi"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "DISPARI",
        canonical: "ODD",
        languages: &["it"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.BETA",
        canonical: "BETA.DIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "DIST.BIN.NEG",
        canonical: "NEGBINOMDIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.BIN.NEG.N",
        canonical: "NEGBINOM.DIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "DIST.BINOM.INTERVALO",
        canonical: "BINOM.DIST.RANGE",
        languages: &["pt"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.BINOM.NEG",
        canonical: "NEGBINOM.DIST",
        languages: &["pt"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "DIST.CHI",
        canonical: "CHIDIST",
        languages: &["pt"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.CHIQ",
        canonical: "CHISQ.DIST",
        languages: &["pt"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DIST.CHIQ.DIR",
        canonical: "CHISQ.DIST.RT",
        languages: &["pt"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.EXPON",
        canonical: "EXPON.DIST",
        languages: &["pt"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.F",
        canonical: "F.DIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DIST.F.CD",
        canonical: "F.DIST.RT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DIST.F.DIR",
        canonical: "F.DIST.RT",
        languages: &["pt"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.GAMA",
        canonical: "GAMMA.DIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "DIST.HIPERGEOM",
        canonical: "HYPGEOMDIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.HIPERGEOM.N",
        canonical: "HYPGEOM.DIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.HIPGEOM",
        canonical: "HYPGEOM.DIST",
        languages: &["pt"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "DIST.LOGNORMAL",
        canonical: "LOGNORMDIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.LOGNORMAL.N",
        canonical: "LOGNORM.DIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.NORM.N",
        canonical: "NORM.DIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.NORMAL",
        canonical: "NORM.DIST",
        languages: &["pt"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "DIST.NORMAL",
        canonical: "NORMDIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "DIST.NORMALLOG",
        canonical: "LOGNORMDIST",
        languages: &["pt"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.NORMLOG",
        canonical: "LOGNORM.DIST",
        languages: &["pt"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "DIST.NORMP",
        canonical: "NORMSDIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.NORMP.N",
        canonical: "NORM.S.DIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.POISSON",
        canonical: "POISSON.DIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "DIST.QUI",
        canonical: "CHIDIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.QUIQUA",
        canonical: "CHISQ.DIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DIST.QUIQUA.CD",
        canonical: "CHISQ.DIST.RT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.S.NORM",
        canonical: "NORM.S.DIST",
        languages: &["pt"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.T",
        canonical: "T.DIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "DIST.T.2C",
        canonical: "T.DIST.2T",
        languages: &["pt"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "DIST.T.BC",
        canonical: "T.DIST.2T",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DIST.T.CD",
        canonical: "T.DIST.RT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DIST.T.DIR",
        canonical: "T.DIST.RT",
        languages: &["pt"],
    },
    // MS: excel/functions/weibull-function
    LocalizedFunctionAlias {
        localized: "DIST.WEIBULL",
        canonical: "WEIBULL",
        languages: &["es"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "DIST.WEIBULL",
        canonical: "WEIBULL.DIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "DISTBETA",
        canonical: "BETADIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "DISTEXPON",
        canonical: "EXPONDIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "DISTF",
        canonical: "FDIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "DISTGAMA",
        canonical: "GAMMADIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "DISTORÇÃO",
        canonical: "SKEW",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "DISTORÇÃO.P",
        canonical: "SKEW.P",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.BETA",
        canonical: "BETA.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "DISTR.BETA",
        canonical: "BETADIST",
        languages: &["es"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "DISTR.BETA.INV",
        canonical: "BETAINV",
        languages: &["es"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.BINOM",
        canonical: "BINOM.DIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "DISTR.BINOM",
        canonical: "BINOMDIST",
        languages: &["es"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.BINOM.N",
        canonical: "BINOM.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "DISTR.BINOM.SERIE",
        canonical: "BINOM.DIST.RANGE",
        languages: &["es"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "DISTR.CHI",
        canonical: "CHIDIST",
        languages: &["es"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.CHICUAD",
        canonical: "CHISQ.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DISTR.CHICUAD.CD",
        canonical: "CHISQ.DIST.RT",
        languages: &["es"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "DISTR.EXP",
        canonical: "EXPONDIST",
        languages: &["es"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.EXP.N",
        canonical: "EXPON.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.EXPON",
        canonical: "EXPON.DIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "DISTR.F",
        canonical: "FDIST",
        languages: &["es"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DISTR.F.CD",
        canonical: "F.DIST.RT",
        languages: &["es"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "DISTR.F.INV",
        canonical: "FINV",
        languages: &["es"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "DISTR.GAMMA",
        canonical: "GAMMADIST",
        languages: &["es"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "DISTR.HIPERGEOM",
        canonical: "HYPGEOMDIST",
        languages: &["es"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.HIPERGEOM.N",
        canonical: "HYPGEOM.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "DISTR.LOG.INV",
        canonical: "LOGINV",
        languages: &["es"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "DISTR.LOG.NORM",
        canonical: "LOGNORMDIST",
        languages: &["es"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.LOGNORM",
        canonical: "LOGNORM.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "DISTR.NORM",
        canonical: "NORMDIST",
        languages: &["es"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "DISTR.NORM.ESTAND",
        canonical: "NORMSDIST",
        languages: &["es"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "DISTR.NORM.ESTAND.INV",
        canonical: "NORMSINV",
        languages: &["es"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.NORM.ESTAND.N",
        canonical: "NORM.S.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/norminv-function
    LocalizedFunctionAlias {
        localized: "DISTR.NORM.INV",
        canonical: "NORMINV",
        languages: &["es"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.NORM.N",
        canonical: "NORM.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "DISTR.T",
        canonical: "TDIST",
        languages: &["es"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "DISTR.T.2C",
        canonical: "T.DIST.2T",
        languages: &["es"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DISTR.T.CD",
        canonical: "T.DIST.RT",
        languages: &["es"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "DISTR.T.INV",
        canonical: "TINV",
        languages: &["es"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.T.N",
        canonical: "T.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "DISTR.WEIBULL",
        canonical: "WEIBULL.DIST",
        languages: &["es"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "DISTRBINOM",
        canonical: "BINOMDIST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.BETA",
        canonical: "BETADIST",
        languages: &["it"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.BETA.N",
        canonical: "BETA.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.BINOM",
        canonical: "BINOMDIST",
        languages: &["it"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.BINOM.N",
        canonical: "BINOM.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.BINOM.NEG",
        canonical: "NEGBINOMDIST",
        languages: &["it"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.BINOM.NEG.N",
        canonical: "NEGBINOM.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.CHI",
        canonical: "CHIDIST",
        languages: &["it"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.CHI.QUAD",
        canonical: "CHISQ.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.CHI.QUAD.DS",
        canonical: "CHISQ.DIST.RT",
        languages: &["it"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.EXP",
        canonical: "EXPONDIST",
        languages: &["it"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.EXP.N",
        canonical: "EXPON.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.F",
        canonical: "FDIST",
        languages: &["it"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.F.DS",
        canonical: "F.DIST.RT",
        languages: &["it"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.GAMMA",
        canonical: "GAMMADIST",
        languages: &["it"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.GAMMA.N",
        canonical: "GAMMA.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.IPERGEOM",
        canonical: "HYPGEOMDIST",
        languages: &["it"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.IPERGEOM.N",
        canonical: "HYPGEOM.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.LOGNORM",
        canonical: "LOGNORMDIST",
        languages: &["it"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.LOGNORM.N",
        canonical: "LOGNORM.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.NORM",
        canonical: "NORMDIST",
        languages: &["it"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.NORM.N",
        canonical: "NORM.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.NORM.ST",
        canonical: "NORMSDIST",
        languages: &["it"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.NORM.ST.N",
        canonical: "NORM.S.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.POISSON",
        canonical: "POISSON.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.T",
        canonical: "TDIST",
        languages: &["it"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.T.2T",
        canonical: "T.DIST.2T",
        languages: &["it"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.T.DS",
        canonical: "T.DIST.RT",
        languages: &["it"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.T.N",
        canonical: "T.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIB.WEIBULL",
        canonical: "WEIBULL.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "DISTRIBF",
        canonical: "F.DIST",
        languages: &["it"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "DISTT",
        canonical: "TDIST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/textsplit-function
    LocalizedFunctionAlias {
        localized: "DIVIDIRTEXTO",
        canonical: "TEXTSPLIT",
        languages: &["pt"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "DMAKS",
        canonical: "DMAX",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "DMEDEL",
        canonical: "DAVERAGE",
        languages: &["sv"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "DMIDDEL",
        canonical: "DAVERAGE",
        languages: &["da"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "DNES",
        canonical: "TODAY",
        languages: &["cs"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "DNI",
        canonical: "DAYS",
        languages: &["pl"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "DNI.360",
        canonical: "DAYS360",
        languages: &["pl"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "DNI.ROBOCZE",
        canonical: "NETWORKDAYS",
        languages: &["pl"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "DNI.ROBOCZE.NIESTAND",
        canonical: "NETWORKDAYS.INTL",
        languages: &["pl"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "DOBBELFAKT",
        canonical: "FACTDOUBLE",
        languages: &["nb"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "DOBBELT.FAKULTET",
        canonical: "FACTDOUBLE",
        languages: &["da"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "DOLAYLI",
        canonical: "INDIRECT",
        languages: &["tr"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "DOLLARBR",
        canonical: "DOLLARFR",
        languages: &["nb"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "DOSADIT",
        canonical: "SUBSTITUTE",
        languages: &["cs"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "DOT",
        canonical: "LINEST",
        languages: &["tr"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "DOĞRU",
        canonical: "TRUE",
        languages: &["tr"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "DPD",
        canonical: "SLN",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "DPOČET",
        canonical: "DCOUNT",
        languages: &["cs"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "DPOČET2",
        canonical: "DCOUNTA",
        languages: &["cs"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "DPRODUKT",
        canonical: "DPRODUCT",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "DPRŮMĚR",
        canonical: "DAVERAGE",
        languages: &["cs"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "DRAAITABEL.OPHALEN",
        canonical: "GETPIVOTDATA",
        languages: &["nl"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DROITE",
        canonical: "RIGHT",
        languages: &["fr"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "DROITEB",
        canonical: "RIGHTB",
        languages: &["fr"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "DROITEREG",
        canonical: "LINEST",
        languages: &["fr"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "DSA",
        canonical: "DDB",
        languages: &["da"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "DSMDOCH.VÝBĚR",
        canonical: "DSTDEV",
        languages: &["cs"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "DSMODCH",
        canonical: "DSTDEVP",
        languages: &["cs"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "DSOUČIN",
        canonical: "DPRODUCT",
        languages: &["cs"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "DSTDAFV",
        canonical: "DSTDEV",
        languages: &["da"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "DSTDAFVP",
        canonical: "DSTDEVP",
        languages: &["da"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "DSTDAV",
        canonical: "DSTDEV",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "DSTDAVP",
        canonical: "DSTDEVP",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "DSUMA",
        canonical: "DSUM",
        languages: &["cs"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "DSUMMA",
        canonical: "DSUM",
        languages: &["sv"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "DSUMMER",
        canonical: "DSUM",
        languages: &["nb"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "DTÆL",
        canonical: "DCOUNT",
        languages: &["da"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "DTÆLV",
        canonical: "DCOUNTA",
        languages: &["da"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "DUBBELE.FACULTEIT",
        canonical: "FACTDOUBLE",
        languages: &["nl"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "DUBBELFAKULTET",
        canonical: "FACTDOUBLE",
        languages: &["sv"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "DURACION",
        canonical: "DURATION",
        languages: &["es"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "DURACION.MODIF",
        canonical: "MDURATION",
        languages: &["es"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "DURATA",
        canonical: "DURATION",
        languages: &["it"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "DURATA.M",
        canonical: "MDURATION",
        languages: &["it"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "DURATA.P",
        canonical: "PDURATION",
        languages: &["it"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "DURAÇÃO",
        canonical: "DURATION",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "DURAÇÃOP",
        canonical: "PDURATION",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "DUREE",
        canonical: "DURATION",
        languages: &["fr"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "DUREE.MODIFIEE",
        canonical: "MDURATION",
        languages: &["fr"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "DUUR",
        canonical: "DURATION",
        languages: &["nl"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "DVAR.VÝBĚR",
        canonical: "DVAR",
        languages: &["cs"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "DVARIANS",
        canonical: "DVAR",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "DVARIANSP",
        canonical: "DVARP",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "DVS",
        canonical: "VDB",
        languages: &["es"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "DWÓJK.NA.DZIES",
        canonical: "BIN2DEC",
        languages: &["pl"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "DWÓJK.NA.SZESN",
        canonical: "BIN2HEX",
        languages: &["pl"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "DWÓJK.NA.ÓSM",
        canonical: "BIN2OCT",
        languages: &["pl"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "DZIES.NA.DWÓJK",
        canonical: "DEC2BIN",
        languages: &["pl"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "DZIES.NA.SZESN",
        canonical: "DEC2HEX",
        languages: &["pl"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "DZIES.NA.ÓSM",
        canonical: "DEC2OCT",
        languages: &["pl"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "DZIESIĘTNA",
        canonical: "DECIMAL",
        languages: &["pl"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "DZIEŃ",
        canonical: "DAY",
        languages: &["pl"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "DZIEŃ.ROBOCZY",
        canonical: "WORKDAY",
        languages: &["pl"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "DZIEŃ.ROBOCZY.NIESTAND",
        canonical: "WORKDAY.INTL",
        languages: &["pl"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "DZIEŃ.TYG",
        canonical: "WEEKDAY",
        languages: &["pl"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "DZIŚ",
        canonical: "TODAY",
        languages: &["pl"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "DZÍSKAT",
        canonical: "DGET",
        languages: &["cs"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "D_İÇ_VERİM_ORANI",
        canonical: "MIRR",
        languages: &["tr"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "DÁTUM",
        canonical: "DATE",
        languages: &["hu"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "DÁTUMTÓLIG",
        canonical: "DATEDIF",
        languages: &["hu"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "DÁTUMÉRTÉK",
        canonical: "DATEVALUE",
        languages: &["hu"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "DÇARP",
        canonical: "MMULT",
        languages: &["tr"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "DÉLKA",
        canonical: "LEN",
        languages: &["cs"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "DÖRTTEBİRLİK",
        canonical: "QUARTILE",
        languages: &["tr"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "DÖRTTEBİRLİK.DHL",
        canonical: "QUARTILE.INC",
        languages: &["tr"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "DÖRTTEBİRLİK.HRC",
        canonical: "QUARTILE.EXC",
        languages: &["tr"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "DÜŞEYARA",
        canonical: "VLOOKUP",
        languages: &["tr"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "DİZEY_TERS",
        canonical: "MINVERSE",
        languages: &["tr"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "DİZİMETİN",
        canonical: "ARRAYTOTEXT",
        languages: &["tr"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "DŁ",
        canonical: "LEN",
        languages: &["pl"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "DŁ.B",
        canonical: "LENB",
        languages: &["pl"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "E",
        canonical: "AND",
        languages: &["it", "pt", "pt-BR"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "ECART.MOYEN",
        canonical: "AVEDEV",
        languages: &["fr"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "ECARTYPE",
        canonical: "STDEV",
        languages: &["fr"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "ECARTYPE.PEARSON",
        canonical: "STDEV.P",
        languages: &["fr"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "ECARTYPE.STANDARD",
        canonical: "STDEV.S",
        languages: &["fr"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "ECARTYPEP",
        canonical: "STDEVP",
        languages: &["fr"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "EDATO",
        canonical: "EDATE",
        languages: &["da"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "EDATUM",
        canonical: "EDATE",
        languages: &["de", "sv"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "EENHEIDMAT",
        canonical: "MUNIT",
        languages: &["nl"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "EFEKTYWNA",
        canonical: "EFFECT",
        languages: &["pl"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "EFETIVA",
        canonical: "EFFECT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "EFFECT.RENTE",
        canonical: "EFFECT",
        languages: &["nl"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "EFFEKTIV",
        canonical: "EFFECT",
        languages: &["de"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "EFFEKTIV.RENTE",
        canonical: "EFFECT",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "EFFETTIVO",
        canonical: "EFFECT",
        languages: &["it"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "EFFRÄNTA",
        canonical: "EFFECT",
        languages: &["sv"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "EFORMÜLSE",
        canonical: "ISFORMULA",
        languages: &["tr"],
    },
    // MS: excel/functions/unique-function
    LocalizedFunctionAlias {
        localized: "EGYEDI",
        canonical: "UNIQUE",
        languages: &["hu"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "EHDOTON.TAI",
        canonical: "XOR",
        languages: &["fi"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "EI",
        canonical: "NOT",
        languages: &["fi"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "EKSAKT",
        canonical: "EXACT",
        languages: &["nb"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "EKSKLUSIVELLER",
        canonical: "XOR",
        languages: &["nb"],
    },
    // MS: excel/functions/exp-function
    LocalizedFunctionAlias {
        localized: "EKSP",
        canonical: "EXP",
        languages: &["nb"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "EKSP.FORDELING",
        canonical: "EXPON.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "EKSP.FORDELING",
        canonical: "EXPONDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "EKSP.FORDELING.N",
        canonical: "EXPON.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "EKSPFORDELING",
        canonical: "EXPONDIST",
        languages: &["da"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "EKSPONENTIAALI.JAKAUMA",
        canonical: "EXPON.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "EKSPONENTIAALIJAKAUMA",
        canonical: "EXPONDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/exp-function
    LocalizedFunctionAlias {
        localized: "EKSPONENTTI",
        canonical: "EXP",
        languages: &["fi"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "ELEGIR",
        canonical: "CHOOSE",
        languages: &["es"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "ELEMAN",
        canonical: "CHOOSE",
        languages: &["tr"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "ELEMENT.KPI.MODUŁU",
        canonical: "CUBEKPIMEMBER",
        languages: &["pl"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "ELEMENT.MODUŁU",
        canonical: "CUBEMEMBER",
        languages: &["pl"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "ELLER",
        canonical: "OR",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "ELSŐ.SZELVÉNYDÁTUM",
        canonical: "COUPNCD",
        languages: &["hu"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "ELTOLÁS",
        canonical: "OFFSET",
        languages: &["hu"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "ELTÉRŐ.EHOZAM",
        canonical: "ODDFYIELD",
        languages: &["hu"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "ELTÉRŐ.EÁR",
        canonical: "ODDFPRICE",
        languages: &["hu"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "ELTÉRŐ.UHOZAM",
        canonical: "ODDLYIELD",
        languages: &["hu"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "ELTÉRŐ.UÁR",
        canonical: "ODDLPRICE",
        languages: &["hu"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "ELŐJEL",
        canonical: "SIGN",
        languages: &["hu"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "EMPILHARH",
        canonical: "HSTACK",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "EMPILHARV",
        canonical: "VSTACK",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "EN",
        canonical: "AND",
        languages: &["nl"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "ENCONTRAR",
        canonical: "FIND",
        languages: &["es"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "ENCONTRARB",
        canonical: "FINDB",
        languages: &["es"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "ENDEREÇO",
        canonical: "ADDRESS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "ENT",
        canonical: "INT",
        languages: &["fr"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "ENTERO",
        canonical: "INT",
        languages: &["es"],
    },
    // MS: excel/functions/unique-function
    LocalizedFunctionAlias {
        localized: "ENTYDIGE",
        canonical: "UNIQUE",
        languages: &["da"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "ENÇOK_OLAN",
        canonical: "MODE",
        languages: &["tr"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "ENÇOK_OLAN.TEK",
        canonical: "MODE.SNGL",
        languages: &["tr"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "ENÇOK_OLAN.ÇOK",
        canonical: "MODE.MULT",
        languages: &["tr"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "EPADYX",
        canonical: "STEYX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "EPURAGE",
        canonical: "CLEAN",
        languages: &["fr"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "EPÄSUORA",
        canonical: "INDIRECT",
        languages: &["fi"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "EPÄTOSI",
        canonical: "FALSE",
        languages: &["fi"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "EQUATION.RANG",
        canonical: "RANK.EQ",
        languages: &["fr"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "EQUIV",
        canonical: "MATCH",
        languages: &["fr"],
    },
    // MS: excel/functions/xmatch-function
    LocalizedFunctionAlias {
        localized: "EQUIV",
        canonical: "XMATCH",
        languages: &["fr"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "ER.ANNUITET",
        canonical: "ISPMT",
        languages: &["nb"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ER.FORMEL",
        canonical: "ISFORMULA",
        languages: &["da"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ER.LIGE",
        canonical: "ISEVEN",
        languages: &["da"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ER.ULIGE",
        canonical: "ISODD",
        languages: &["da"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "ERF.PRECIS",
        canonical: "ERF.PRECISE",
        languages: &["fr"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "ERFC.PRECIS",
        canonical: "ERFC.PRECISE",
        languages: &["fr"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ERFORMEL",
        canonical: "ISFORMULA",
        languages: &["nb"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "ERISNIMI",
        canonical: "PROPER",
        languages: &["fi"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ERODDE",
        canonical: "ISODD",
        languages: &["nb"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "EROTUSTEN.NELIÖSUMMA",
        canonical: "SUMXMY2",
        languages: &["fi"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ERPARTALL",
        canonical: "ISEVEN",
        languages: &["nb"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "ERR.STD.YX",
        canonical: "STEYX",
        languages: &["it"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "ERREUR.TYPE.XY",
        canonical: "STEYX",
        languages: &["fr"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "ERROR.TIPICO.XY",
        canonical: "STEYX",
        languages: &["es"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "ERRORE.TIPO",
        canonical: "ERROR.TYPE",
        languages: &["it"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ERSETZEN",
        canonical: "REPLACE",
        languages: &["de"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ERSETZENB",
        canonical: "REPLACEB",
        languages: &["de"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ERSTAT",
        canonical: "REPLACE",
        languages: &["da"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ERSTATB",
        canonical: "REPLACEB",
        languages: &["da"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ERSÄTT",
        canonical: "REPLACE",
        languages: &["sv"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ERSÄTTB",
        canonical: "REPLACEB",
        languages: &["sv"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ES.IMPAR",
        canonical: "ISODD",
        languages: &["es"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ES.PAR",
        canonical: "ISEVEN",
        languages: &["es"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "ESC.PERCENT.RANGO",
        canonical: "PERCENTRANK.EXC",
        languages: &["it"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "ESC.PERCENTILE",
        canonical: "PERCENTILE.EXC",
        languages: &["it"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "ESC.QUARTILE",
        canonical: "QUARTILE.EXC",
        languages: &["it"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "ESCOLHER",
        canonical: "CHOOSE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ESFORMULA",
        canonical: "ISFORMULA",
        languages: &["es"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "ESPACIOS",
        canonical: "TRIM",
        languages: &["es"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "ESPANDI",
        canonical: "EXPAND",
        languages: &["it"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "ESQUERDA",
        canonical: "LEFT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "ESQUERDAB",
        canonical: "LEFTB",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "EST.IMPAIR",
        canonical: "ISODD",
        languages: &["fr"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "EST.PAIR",
        canonical: "ISEVEN",
        languages: &["fr"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ESTFORMULE",
        canonical: "ISFORMULA",
        languages: &["fr"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "ESTIMACION.LINEAL",
        canonical: "LINEST",
        languages: &["es"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "ESTIMACION.LOGARITMICA",
        canonical: "LOGEST",
        languages: &["es"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "ET",
        canonical: "AND",
        languages: &["fr"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "ETKİN",
        canonical: "EFFECT",
        languages: &["tr"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "ETOPLA",
        canonical: "SUMIF",
        languages: &["tr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "ETSI",
        canonical: "FIND",
        languages: &["fi"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "ETSIB",
        canonical: "FINDB",
        languages: &["fi"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "ETUMERKKI",
        canonical: "SIGN",
        languages: &["fi"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "EURO",
        canonical: "DOLLAR",
        languages: &["nl"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "EURO.BR",
        canonical: "DOLLARFR",
        languages: &["nl"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "EURO.DE",
        canonical: "DOLLARDE",
        languages: &["nl"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "EX.OF",
        canonical: "XOR",
        languages: &["nl"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "EXAKT",
        canonical: "EXACT",
        languages: &["sv"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "EXATO",
        canonical: "EXACT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "EXP.ELOSZL",
        canonical: "EXPON.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "EXP.ELOSZLÁS",
        canonical: "EXPONDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "EXP.LICZBY.ZESP",
        canonical: "IMEXP",
        languages: &["pl"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "EXPANDERA",
        canonical: "EXPAND",
        languages: &["sv"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "EXPANDIR",
        canonical: "EXPAND",
        languages: &["es", "pt"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "EXPON.FÖRD",
        canonical: "EXPON.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "EXPON.VERD",
        canonical: "EXPONDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "EXPON.VERD.N",
        canonical: "EXPON.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "EXPON.VERT",
        canonical: "EXPON.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "EXPONVERT",
        canonical: "EXPONDIST",
        languages: &["de"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "EXPREGR",
        canonical: "LOGEST",
        languages: &["sv"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "EXPTREND",
        canonical: "GROWTH",
        languages: &["sv"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "EXT.TEXTO",
        canonical: "MID",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "EXT.TEXTOB",
        canonical: "MIDB",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "EXTEXT",
        canonical: "MID",
        languages: &["sv"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "EXTEXTB",
        canonical: "MIDB",
        languages: &["sv"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "EXTRAE",
        canonical: "MID",
        languages: &["es"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "EXTRAEB",
        canonical: "MIDB",
        languages: &["es"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "EĞER",
        canonical: "IF",
        languages: &["tr"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "EĞERHATA",
        canonical: "IFERROR",
        languages: &["tr"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "EĞERORTALAMA",
        canonical: "AVERAGEIF",
        languages: &["tr"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "EĞERYOKSA",
        canonical: "IFNA",
        languages: &["tr"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "EĞİLİM",
        canonical: "TREND",
        languages: &["tr"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "EĞİM",
        canonical: "SLOPE",
        languages: &["tr"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.DAĞ",
        canonical: "F.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.DAĞ.SAĞK",
        canonical: "F.DIST.RT",
        languages: &["tr"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.ELOSZL",
        canonical: "F.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "F.ELOSZLÁS",
        canonical: "FDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.ELOSZLÁS.JOBB",
        canonical: "F.DIST.RT",
        languages: &["hu"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.FORDELING",
        canonical: "F.DIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.FORDELING.H",
        canonical: "F.DIST.RT",
        languages: &["nb"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.FÖRD",
        canonical: "F.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.FÖRD.RT",
        canonical: "F.DIST.RT",
        languages: &["sv"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "F.INV.H",
        canonical: "F.INV.RT",
        languages: &["nb"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "F.INV.RE",
        canonical: "F.INV.RT",
        languages: &["de"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "F.INV.RECHTS",
        canonical: "F.INV.RT",
        languages: &["nl"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "F.INVERSE",
        canonical: "FINV",
        languages: &["nl"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "F.INVERZ",
        canonical: "F.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "F.INVERZ.JOBB",
        canonical: "F.INV.RT",
        languages: &["hu"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.JAKAUMA",
        canonical: "F.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.JAKAUMA.OH",
        canonical: "F.DIST.RT",
        languages: &["fi"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "F.KÄÄNT",
        canonical: "F.INV",
        languages: &["fi"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "F.KÄÄNT.OH",
        canonical: "F.INV.RT",
        languages: &["fi"],
    },
    // MS: excel/functions/f-test-function
    LocalizedFunctionAlias {
        localized: "F.PRÓB",
        canonical: "F.TEST",
        languages: &["hu"],
    },
    // MS: excel/functions/ftest-function
    LocalizedFunctionAlias {
        localized: "F.PRÓBA",
        canonical: "FTEST",
        languages: &["hu"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "F.TERS",
        canonical: "F.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "F.TERS.SAĞK",
        canonical: "F.INV.RT",
        languages: &["tr"],
    },
    // MS: excel/functions/f-test-function
    LocalizedFunctionAlias {
        localized: "F.TESTI",
        canonical: "F.TEST",
        languages: &["fi"],
    },
    // MS: excel/functions/ftest-function
    LocalizedFunctionAlias {
        localized: "F.TOETS",
        canonical: "FTEST",
        languages: &["nl"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.VERD",
        canonical: "F.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.VERD.RECHTS",
        canonical: "F.DIST.RT",
        languages: &["nl"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "F.VERDELING",
        canonical: "FDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.VERT",
        canonical: "F.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.VERT.RE",
        canonical: "F.DIST.RT",
        languages: &["de"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "F.ОБР",
        canonical: "F.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "F.ОБР.ПХ",
        canonical: "F.INV.RT",
        languages: &["ru"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "F.РАСП",
        canonical: "F.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "F.РАСП.ПХ",
        canonical: "F.DIST.RT",
        languages: &["ru"],
    },
    // MS: excel/functions/f-test-function
    LocalizedFunctionAlias {
        localized: "F.ТЕСТ",
        canonical: "F.TEST",
        languages: &["ru"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "FACT.DOBLE",
        canonical: "FACTDOUBLE",
        languages: &["es"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "FACULTEIT",
        canonical: "FACT",
        languages: &["nl"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "FAKT",
        canonical: "FACT",
        languages: &["hu"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "FAKTDUPLA",
        canonical: "FACTDOUBLE",
        languages: &["hu"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "FAKTORIÁL",
        canonical: "FACT",
        languages: &["cs"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "FAKULTET",
        canonical: "FACT",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "FAKULTÄT",
        canonical: "FACT",
        languages: &["de"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "FALSCH",
        canonical: "FALSE",
        languages: &["de"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "FALSK",
        canonical: "FALSE",
        languages: &["da"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "FALSO",
        canonical: "FALSE",
        languages: &["es", "it", "pt", "pt-BR"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "FASTSATT",
        canonical: "FIXED",
        languages: &["nb"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "FASTTAL",
        canonical: "FIXED",
        languages: &["sv"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "FATDUPLO",
        canonical: "FACTDOUBLE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "FATO",
        canonical: "FACT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "FATT.DOPPIO",
        canonical: "FACTDOUBLE",
        languages: &["it"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "FATTORIALE",
        canonical: "FACT",
        languages: &["it"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "FAUX",
        canonical: "FALSE",
        languages: &["fr"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "FAİZORANI",
        canonical: "INTRATE",
        languages: &["tr"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "FAİZTUTARI",
        canonical: "IPMT",
        languages: &["tr"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "FAİZ_ORANI",
        canonical: "RATE",
        languages: &["tr"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "FAŁSZ",
        canonical: "FALSE",
        languages: &["pl"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "FDAĞ",
        canonical: "FDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "FECHA",
        canonical: "DATE",
        languages: &["es"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "FECHA.MES",
        canonical: "EDATE",
        languages: &["es"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "FEHLER.TYP",
        canonical: "ERROR.TYPE",
        languages: &["de"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "FEIL.TYPE",
        canonical: "ERROR.TYPE",
        languages: &["nb"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FEILF",
        canonical: "ERF",
        languages: &["nb"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FEILF.PRESIS",
        canonical: "ERF.PRECISE",
        languages: &["nb"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FEILFK",
        canonical: "ERFC",
        languages: &["nb"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "FEILFK.PRESIS",
        canonical: "ERFC.PRECISE",
        languages: &["nb"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FEJLFUNK",
        canonical: "ERF",
        languages: &["da"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FEJLFUNK.KOMP",
        canonical: "ERFC",
        languages: &["da"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "FEJLTYPE",
        canonical: "ERROR.TYPE",
        languages: &["da"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FELF",
        canonical: "ERF",
        languages: &["sv"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FELF.EXAKT",
        canonical: "ERF.PRECISE",
        languages: &["sv"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FELFK",
        canonical: "ERFC",
        languages: &["sv"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "FELFK.EXAKT",
        canonical: "ERFC.PRECISE",
        languages: &["sv"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "FERDESÉG",
        canonical: "SKEW",
        languages: &["hu"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "FERDESÉG.P",
        canonical: "SKEW.P",
        languages: &["hu"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "FEST",
        canonical: "FIXED",
        languages: &["de"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "FEUILLE",
        canonical: "SHEET",
        languages: &["fr"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "FEUILLES",
        canonical: "SHEETS",
        languages: &["fr"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "FFORDELING",
        canonical: "FDIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "FFORDELING.INVERS",
        canonical: "FINV",
        languages: &["nb"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "FFÖRD",
        canonical: "FDIST",
        languages: &["sv"],
    },
    // MS: excel/functions/phi-function
    LocalizedFunctionAlias {
        localized: "FI",
        canonical: "PHI",
        languages: &["es", "hu"],
    },
    // MS: excel/functions/phi-function
    LocalizedFunctionAlias {
        localized: "FII",
        canonical: "PHI",
        languages: &["fi"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "FILA",
        canonical: "ROW",
        languages: &["es"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "FILAS",
        canonical: "ROWS",
        languages: &["es"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "FILTRARXML",
        canonical: "FILTERXML",
        languages: &["pt"],
    },
    // MS: excel/functions/filter-function
    LocalizedFunctionAlias {
        localized: "FILTRE",
        canonical: "FILTER",
        languages: &["fr"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "FILTRE.XML",
        canonical: "FILTERXML",
        languages: &["fr"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "FILTRERXML",
        canonical: "FILTERXML",
        languages: &["da"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "FILTRO.XML",
        canonical: "FILTERXML",
        languages: &["it"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "FILTROXML",
        canonical: "FILTERXML",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "FIMMÊS",
        canonical: "EOMONTH",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "FIN.MES",
        canonical: "EOMONTH",
        languages: &["es"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "FIN.MOIS",
        canonical: "EOMONTH",
        languages: &["fr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "FINDEN",
        canonical: "FIND",
        languages: &["de"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "FINDENB",
        canonical: "FINDB",
        languages: &["de"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "FINE.MESE",
        canonical: "EOMONTH",
        languages: &["it"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "FINN.KOLONNE",
        canonical: "HLOOKUP",
        languages: &["nb"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "FINN.RAD",
        canonical: "VLOOKUP",
        languages: &["nb"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "FISHER.INV",
        canonical: "FISHERINV",
        languages: &["nl"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "FISHER.INVERSE",
        canonical: "FISHERINV",
        languages: &["fr"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "FISHER.KÄÄNT",
        canonical: "FISHERINV",
        languages: &["fi"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "FISHERTERS",
        canonical: "FISHERINV",
        languages: &["tr"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "FISSO",
        canonical: "FIXED",
        languages: &["it"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "FIX",
        canonical: "FIXED",
        languages: &["hu"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "FIXA",
        canonical: "FIXED",
        languages: &["pt"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "FIXO",
        canonical: "FIXED",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "FJAKAUMA",
        canonical: "FDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "FJAKAUMA.KÄÄNT",
        canonical: "FINV",
        languages: &["fi"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "FKERES",
        canonical: "VLOOKUP",
        languages: &["hu"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "FOGLI",
        canonical: "SHEETS",
        languages: &["it"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "FOGLIO",
        canonical: "SHEET",
        languages: &["it"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "FOK",
        canonical: "DEGREES",
        languages: &["hu"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "FOLHA",
        canonical: "SHEET",
        languages: &["pt"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "FOLHAS",
        canonical: "SHEETS",
        languages: &["pt"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "FONEETTINEN",
        canonical: "PHONETIC",
        languages: &["fi"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "FONETICO",
        canonical: "PHONETIC",
        languages: &["es"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "FONETIKUS",
        canonical: "PHONETIC",
        languages: &["hu"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "FONETISCH",
        canonical: "PHONETIC",
        languages: &["nl"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "FONETISK",
        canonical: "PHONETIC",
        languages: &["da"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "FONÉTICA",
        canonical: "PHONETIC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "FORINT",
        canonical: "DOLLAR",
        languages: &["hu"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "FORINT.DEC",
        canonical: "DOLLARDE",
        languages: &["hu"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "FORINT.TÖRT",
        canonical: "DOLLARFR",
        languages: &["hu"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "FORKLARINGSGRAD",
        canonical: "RSQ",
        languages: &["da"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FORMELTEKST",
        canonical: "FORMULATEXT",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FORMELTEXT",
        canonical: "FORMULATEXT",
        languages: &["de", "sv"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FORMULETEKST",
        canonical: "FORMULATEXT",
        languages: &["nl"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FORMULETEXTE",
        canonical: "FORMULATEXT",
        languages: &["fr"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FORMUŁA.TEKST",
        canonical: "FORMULATEXT",
        languages: &["pl"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FORMÜLMETNİ",
        canonical: "FORMULATEXT",
        languages: &["tr"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "FORSKYDNING",
        canonical: "OFFSET",
        languages: &["da"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "FORSKYVNING",
        canonical: "OFFSET",
        languages: &["nb"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "FORTEGN",
        canonical: "SIGN",
        languages: &["nb"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "FORØGELSE",
        canonical: "GROWTH",
        languages: &["da"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FOUT.COMPLEMENT",
        canonical: "ERFC",
        languages: &["nl"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "FOUT.COMPLEMENT.NAUWKEURIG",
        canonical: "ERFC.PRECISE",
        languages: &["nl"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FOUTFUNCTIE",
        canonical: "ERF",
        languages: &["nl"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FOUTFUNCTIE.NAUWKEURIG",
        canonical: "ERF.PRECISE",
        languages: &["nl"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "FRAC.AÑO",
        canonical: "YEARFRAC",
        languages: &["es"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "FRACTION.ANNEE",
        canonical: "YEARFRAC",
        languages: &["fr"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "FRAGMENT.TEKSTU",
        canonical: "MID",
        languages: &["pl"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "FRAGMENT.TEKSTU.B",
        canonical: "MIDB",
        languages: &["pl"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "FRAKTIL",
        canonical: "PERCENTILE",
        languages: &["da"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "FRAKTIL.MEDTAG",
        canonical: "PERCENTILE.INC",
        languages: &["da"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "FRAKTIL.UDELAD",
        canonical: "PERCENTILE.EXC",
        languages: &["da"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "FRAZIONE.ANNO",
        canonical: "YEARFRAC",
        languages: &["it"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "FRAÇÃOANO",
        canonical: "YEARFRAC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "FRECUENCIA",
        canonical: "FREQUENCY",
        languages: &["es"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "FREKVENS",
        canonical: "FREQUENCY",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "FREQUENCE",
        canonical: "FREQUENCY",
        languages: &["fr"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "FREQUENZA",
        canonical: "FREQUENCY",
        languages: &["it"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "FREQUÊNCIA",
        canonical: "FREQUENCY",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "FTERS",
        canonical: "FINV",
        languages: &["tr"],
    },
    // MS: excel/functions/ftest-function
    LocalizedFunctionAlias {
        localized: "FTESTI",
        canonical: "FTEST",
        languages: &["fi"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FUN.ERROR",
        canonical: "ERF",
        languages: &["es"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FUN.ERROR.COMPL",
        canonical: "ERFC",
        languages: &["es"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "FUN.ERROR.COMPL.EXACTO",
        canonical: "ERFC.PRECISE",
        languages: &["es"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FUN.ERROR.EXACTO",
        canonical: "ERF.PRECISE",
        languages: &["es"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FUNCERRO",
        canonical: "ERF",
        languages: &["pt"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FUNCERRO.PRECISO",
        canonical: "ERF.PRECISE",
        languages: &["pt"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FUNCERROCOMPL",
        canonical: "ERFC",
        languages: &["pt"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "FUNCERROCOMPL.PRECISO",
        canonical: "ERFC.PRECISE",
        languages: &["pt"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FUNERRO",
        canonical: "ERF",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FUNERRO.PRECISO",
        canonical: "ERF.PRECISE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FUNERROCOMPL",
        canonical: "ERFC",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "FUNERROCOMPL.PRECISO",
        canonical: "ERFC.PRECISE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FUNKCJA.BŁ",
        canonical: "ERF",
        languages: &["pl"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FUNKCJA.BŁ.DOKŁ",
        canonical: "ERF.PRECISE",
        languages: &["pl"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "FUNZ.ERRORE",
        canonical: "ERF",
        languages: &["it"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "FUNZ.ERRORE.COMP",
        canonical: "ERFC",
        languages: &["it"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "FUNZ.ERRORE.COMP.PRECISA",
        canonical: "ERFC.PRECISE",
        languages: &["it"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "FUNZ.ERRORE.PRECISA",
        canonical: "ERF.PRECISE",
        languages: &["it"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "FURIGANA",
        canonical: "PHONETIC",
        languages: &["it", "nb"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "FVERT",
        canonical: "FDIST",
        languages: &["de"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "FVTABEL",
        canonical: "FVSCHEDULE",
        languages: &["da"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FÓRMULA.TEXTO",
        canonical: "FORMULATEXT",
        languages: &["pt"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "FÓRMULATEXTO",
        canonical: "FORMULATEXT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "FÖRRÄNTNING",
        canonical: "FVSCHEDULE",
        languages: &["sv"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "FÖRSKJUTNING",
        canonical: "OFFSET",
        languages: &["sv"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "FÜGG.HALMOZÁS",
        canonical: "VSTACK",
        languages: &["hu"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "FŰZ",
        canonical: "CONCAT",
        languages: &["hu"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "FРАСП",
        canonical: "FDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "FРАСПОБР",
        canonical: "FINV",
        languages: &["ru"],
    },
    // MS: excel/functions/z-test-function
    LocalizedFunctionAlias {
        localized: "G.TEST",
        canonical: "Z.TEST",
        languages: &["de"],
    },
    // MS: excel/functions/gamma-function
    LocalizedFunctionAlias {
        localized: "GAMA",
        canonical: "GAMMA",
        languages: &["pt", "pt-BR", "tr"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "GAMA.DAĞ",
        canonical: "GAMMA.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/gamma-inv-function
    LocalizedFunctionAlias {
        localized: "GAMA.TERS",
        canonical: "GAMMA.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "GAMADAĞ",
        canonical: "GAMMADIST",
        languages: &["tr"],
    },
    // MS: excel/functions/gammaln-function
    LocalizedFunctionAlias {
        localized: "GAMALN",
        canonical: "GAMMALN",
        languages: &["tr"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMALN.DUYARLI",
        canonical: "GAMMALN.PRECISE",
        languages: &["tr"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "GAMATERS",
        canonical: "GAMMAINV",
        languages: &["tr"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.ELOSZL",
        canonical: "GAMMA.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.ELOSZLÁS",
        canonical: "GAMMADIST",
        languages: &["hu"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.FORDELING",
        canonical: "GAMMA.DIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.FÖRD",
        canonical: "GAMMA.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/gamma-inv-function
    LocalizedFunctionAlias {
        localized: "GAMMA.INV.N",
        canonical: "GAMMA.INV",
        languages: &["nl"],
    },
    // MS: excel/functions/gamma-inv-function
    LocalizedFunctionAlias {
        localized: "GAMMA.INVERZ",
        canonical: "GAMMA.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.JAKAUMA",
        canonical: "GAMMA.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/gammaln-function
    LocalizedFunctionAlias {
        localized: "GAMMA.LN",
        canonical: "GAMMALN",
        languages: &["es", "nl"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMMA.LN.EXACTO",
        canonical: "GAMMALN.PRECISE",
        languages: &["es"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMMA.LN.NAUWKEURIG",
        canonical: "GAMMALN.PRECISE",
        languages: &["nl"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.VERD",
        canonical: "GAMMADIST",
        languages: &["nl"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.VERD.N",
        canonical: "GAMMA.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "GAMMA.VERT",
        canonical: "GAMMA.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "GAMMAFORDELING",
        canonical: "GAMMADIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "GAMMAJAKAUMA",
        canonical: "GAMMADIST",
        languages: &["fi"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "GAMMAJAKAUMA.KÄÄNT",
        canonical: "GAMMAINV",
        languages: &["fi"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMMALN.EXAKT",
        canonical: "GAMMALN.PRECISE",
        languages: &["sv"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMMALN.GENAU",
        canonical: "GAMMALN.PRECISE",
        languages: &["de"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMMALN.PONTOS",
        canonical: "GAMMALN.PRECISE",
        languages: &["hu"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMMALN.PRESIS",
        canonical: "GAMMALN.PRECISE",
        languages: &["nb"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "GAMMALN.TARKKA",
        canonical: "GAMMALN.PRECISE",
        languages: &["fi"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "GAMMAVERT",
        canonical: "GAMMADIST",
        languages: &["de"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "GANZZAHL",
        canonical: "INT",
        languages: &["de"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "GAUCHE",
        canonical: "LEFT",
        languages: &["fr"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "GAUCHEB",
        canonical: "LEFTB",
        languages: &["fr"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "GAUSSF.GENAU",
        canonical: "ERF.PRECISE",
        languages: &["de"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "GAUSSFEHLER",
        canonical: "ERF",
        languages: &["de"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "GAUSSFKOMPL",
        canonical: "ERFC",
        languages: &["de"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "GAUSSFKOMPL.GENAU",
        canonical: "ERFC.PRECISE",
        languages: &["de"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "GD",
        canonical: "FV",
        languages: &["tr"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "GDA",
        canonical: "DDB",
        languages: &["de"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "GDA2",
        canonical: "DB",
        languages: &["de"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "GDPROGRAM",
        canonical: "FVSCHEDULE",
        languages: &["tr"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "GEHEEL",
        canonical: "TRUNC",
        languages: &["nl"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "GELIJK",
        canonical: "EXACT",
        languages: &["nl"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "GEM.DEVIATIE",
        canonical: "AVEDEV",
        languages: &["nl"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "GEMENER",
        canonical: "LOWER",
        languages: &["sv"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "GEMIDDELDE",
        canonical: "AVERAGE",
        languages: &["nl"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "GEMIDDELDE.ALS",
        canonical: "AVERAGEIF",
        languages: &["nl"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "GEMIDDELDEA",
        canonical: "AVERAGEA",
        languages: &["nl"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "GEMIDDELDEN.ALS",
        canonical: "AVERAGEIFS",
        languages: &["nl"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "GENTAG",
        canonical: "REPT",
        languages: &["da"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "GENİŞLET",
        canonical: "EXPAND",
        languages: &["tr"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "GEOMIDDELVÆRDI",
        canonical: "GEOMEAN",
        languages: &["da"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "GEOMITTEL",
        canonical: "GEOMEAN",
        languages: &["de"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "GEOORT",
        canonical: "GEOMEAN",
        languages: &["tr"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "GERADE",
        canonical: "EVEN",
        languages: &["de"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "GERÇEKFAİZ",
        canonical: "ACCRINT",
        languages: &["tr"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "GERÇEKFAİZV",
        canonical: "ACCRINTM",
        languages: &["tr"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "GERÇEKLEŞENYATIRIMGETİRİSİ",
        canonical: "RRI",
        languages: &["tr"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "GESTUTZTMITTEL",
        canonical: "TRIMMEAN",
        languages: &["de"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "GETRIMD.GEM",
        canonical: "TRIMMEAN",
        languages: &["nl"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "GETRIN",
        canonical: "GESTEP",
        languages: &["da"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "GETİRİ",
        canonical: "RECEIVED",
        languages: &["tr"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "GGANZZAHL",
        canonical: "GESTEP",
        languages: &["de"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "GGD",
        canonical: "GCD",
        languages: &["nl"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "GGT",
        canonical: "GCD",
        languages: &["de"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "GIORNI",
        canonical: "DAYS",
        languages: &["it"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "GIORNI.CED",
        canonical: "COUPDAYS",
        languages: &["it"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "GIORNI.CED.INIZ.LIQ",
        canonical: "COUPDAYBS",
        languages: &["it"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "GIORNI.CED.NUOVA",
        canonical: "COUPDAYSNC",
        languages: &["it"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "GIORNI.LAVORATIVI.TOT",
        canonical: "NETWORKDAYS",
        languages: &["it"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "GIORNI.LAVORATIVI.TOT.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["it"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "GIORNO",
        canonical: "DAY",
        languages: &["it"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "GIORNO.LAVORATIVO",
        canonical: "WORKDAY",
        languages: &["it"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "GIORNO.LAVORATIVO.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["it"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "GIORNO.SETTIMANA",
        canonical: "WEEKDAY",
        languages: &["it"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "GIORNO360",
        canonical: "DAYS360",
        languages: &["it"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "GIR",
        canonical: "MIRR",
        languages: &["nl"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "GJENNOMSNITT",
        canonical: "AVERAGE",
        languages: &["nb"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "GJENNOMSNITT.GEOMETRISK",
        canonical: "GEOMEAN",
        languages: &["nb"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "GJENNOMSNITT.HARMONISK",
        canonical: "HARMEAN",
        languages: &["nb"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "GJENNOMSNITT.HVIS.SETT",
        canonical: "AVERAGEIFS",
        languages: &["nb"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "GJENNOMSNITTA",
        canonical: "AVERAGEA",
        languages: &["nb"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "GJENNOMSNITTHVIS",
        canonical: "AVERAGEIF",
        languages: &["nb"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "GJENNOMSNITTSAVVIK",
        canonical: "AVEDEV",
        languages: &["nb"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "GJENTA",
        canonical: "REPT",
        languages: &["nb"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "GLÄTTEN",
        canonical: "TRIM",
        languages: &["de"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "GODZINA",
        canonical: "HOUR",
        languages: &["pl"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "GRAD",
        canonical: "DEGREES",
        languages: &["de"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "GRADEN",
        canonical: "DEGREES",
        languages: &["nl"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "GRADER",
        canonical: "DEGREES",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "GRADI",
        canonical: "DEGREES",
        languages: &["it"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "GRADOS",
        canonical: "DEGREES",
        languages: &["es"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "GRANDE",
        canonical: "LARGE",
        languages: &["it"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "GRANDE.VALEUR",
        canonical: "LARGE",
        languages: &["fr"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "GRAUS",
        canonical: "DEGREES",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "GRENSE.BINOM",
        canonical: "CRITBINOM",
        languages: &["nb"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "GRENSEVERDI",
        canonical: "GESTEP",
        languages: &["nb"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "GROEI",
        canonical: "GROWTH",
        languages: &["nl"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "GROOTSTE",
        canonical: "LARGE",
        languages: &["nl"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "GROSS",
        canonical: "UPPER",
        languages: &["de"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "GROSS2",
        canonical: "PROPER",
        languages: &["de"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "GROTER.DAN",
        canonical: "GESTEP",
        languages: &["nl"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "GRUNNTALL",
        canonical: "BASE",
        languages: &["nb"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "GTEST",
        canonical: "ZTEST",
        languages: &["de"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "GYAKORISÁG",
        canonical: "FREQUENCY",
        languages: &["hu"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "GYÖK",
        canonical: "SQRT",
        languages: &["hu"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "GYÖKPI",
        canonical: "SQRTPI",
        languages: &["hu"],
    },
    // MS: excel/functions/rtd-function
    LocalizedFunctionAlias {
        localized: "GZV",
        canonical: "RTD",
        languages: &["tr"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "GÜN",
        canonical: "DAY",
        languages: &["tr"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "GÜN360",
        canonical: "DAYS360",
        languages: &["tr"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "GÜNSAY",
        canonical: "DAYS",
        languages: &["tr"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "GÜVENİLİRLİK.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["tr"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "GÜVENİLİRLİK.T",
        canonical: "CONFIDENCE.T",
        languages: &["tr"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "GÜVENİRLİK",
        canonical: "CONFIDENCE",
        languages: &["tr"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "H.YDELSE",
        canonical: "PPMT",
        languages: &["da"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "HA",
        canonical: "IF",
        languages: &["hu"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "HAELSŐIGAZ",
        canonical: "IFS",
        languages: &["hu"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "HAFTANINGÜNÜ",
        canonical: "WEEKDAY",
        languages: &["tr"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "HAFTASAY",
        canonical: "WEEKNUM",
        languages: &["tr"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "HAHIBA",
        canonical: "IFERROR",
        languages: &["hu"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "HAHIÁNYZIK",
        canonical: "IFNA",
        languages: &["hu"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "HAKU",
        canonical: "LOOKUP",
        languages: &["fi"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "HALLAR",
        canonical: "SEARCH",
        languages: &["es"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "HALLARB",
        canonical: "SEARCHB",
        languages: &["es"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "HAMIS",
        canonical: "FALSE",
        languages: &["hu"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "HARM.GEM",
        canonical: "HARMEAN",
        languages: &["nl"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "HARM.KÖZÉP",
        canonical: "HARMEAN",
        languages: &["hu"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "HARMIDDELVÆRDI",
        canonical: "HARMEAN",
        languages: &["da"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "HARMITTEL",
        canonical: "HARMEAN",
        languages: &["de"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "HARMMEDEL",
        canonical: "HARMEAN",
        languages: &["sv"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "HARORT",
        canonical: "HARMEAN",
        languages: &["tr"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "HATA.TİPİ",
        canonical: "ERROR.TYPE",
        languages: &["tr"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "HATAİŞLEV",
        canonical: "ERF",
        languages: &["tr"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "HATAİŞLEV.DUYARLI",
        canonical: "ERF.PRECISE",
        languages: &["tr"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "HATVÁNY",
        canonical: "POWER",
        languages: &["hu"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEKSABIN",
        canonical: "HEX2BIN",
        languages: &["fi"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEKSADES",
        canonical: "HEX2DEC",
        languages: &["fi"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEKSAOKT",
        canonical: "HEX2OCT",
        languages: &["fi"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEKSTILBIN",
        canonical: "HEX2BIN",
        languages: &["nb"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEKSTILDES",
        canonical: "HEX2DEC",
        languages: &["nb"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEKSTILOKT",
        canonical: "HEX2OCT",
        languages: &["nb"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "HELTAL",
        canonical: "INT",
        languages: &["sv"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "HELTALL",
        canonical: "INT",
        languages: &["nb"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "HELYETTE",
        canonical: "SUBSTITUTE",
        languages: &["hu"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "HENTPIVOTDATA",
        canonical: "GETPIVOTDATA",
        languages: &["nb"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "HERHALING",
        canonical: "REPT",
        languages: &["nl"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "HEURE",
        canonical: "HOUR",
        languages: &["fr"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "HEUTE",
        canonical: "TODAY",
        languages: &["de"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEX.A.BIN",
        canonical: "HEX2BIN",
        languages: &["es"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEX.A.DEC",
        canonical: "HEX2DEC",
        languages: &["es"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEX.A.OCT",
        canonical: "HEX2OCT",
        languages: &["es"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEX.BIN",
        canonical: "HEX2BIN",
        languages: &["hu"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEX.BINARIO",
        canonical: "HEX2BIN",
        languages: &["it"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEX.DEC",
        canonical: "HEX2DEC",
        languages: &["hu"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEX.DECIMALE",
        canonical: "HEX2DEC",
        languages: &["it"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEX.N.BIN",
        canonical: "HEX2BIN",
        languages: &["nl"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEX.N.DEC",
        canonical: "HEX2DEC",
        languages: &["nl"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEX.N.OCT",
        canonical: "HEX2OCT",
        languages: &["nl"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEX.OCT",
        canonical: "HEX2OCT",
        languages: &["it"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEX.OKT",
        canonical: "HEX2OCT",
        languages: &["hu"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEX.TIL.BIN",
        canonical: "HEX2BIN",
        languages: &["da"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEX.TIL.DEC",
        canonical: "HEX2DEC",
        languages: &["da"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEX.TIL.OKT",
        canonical: "HEX2OCT",
        languages: &["da"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEX.TILL.BIN",
        canonical: "HEX2BIN",
        languages: &["sv"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEX.TILL.DEC",
        canonical: "HEX2DEC",
        languages: &["sv"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEX.TILL.OKT",
        canonical: "HEX2OCT",
        languages: &["sv"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEXABIN",
        canonical: "HEX2BIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEXADEC",
        canonical: "HEX2DEC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEXAOCT",
        canonical: "HEX2OCT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEXBIN",
        canonical: "HEX2BIN",
        languages: &["fr"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEXDEC",
        canonical: "HEX2DEC",
        languages: &["fr"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "HEXINBIN",
        canonical: "HEX2BIN",
        languages: &["de"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "HEXINDEZ",
        canonical: "HEX2DEC",
        languages: &["de"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEXINOKT",
        canonical: "HEX2OCT",
        languages: &["de"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "HEXOCT",
        canonical: "HEX2OCT",
        languages: &["fr"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "HIBA.TÍPUS",
        canonical: "ERROR.TYPE",
        languages: &["hu"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "HIBAF",
        canonical: "ERF",
        languages: &["hu"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "HIBAF.KOMPLEMENTER",
        canonical: "ERFC",
        languages: &["hu"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "HIBAF.PONTOS",
        canonical: "ERF.PRECISE",
        languages: &["hu"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "HIBAFKOMPLEMENTER.PONTOS",
        canonical: "ERFC.PRECISE",
        languages: &["hu"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "HINTA",
        canonical: "PRICE",
        languages: &["fi"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "HINTA.DISK",
        canonical: "PRICEDISC",
        languages: &["fi"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "HINTA.LUNASTUS",
        canonical: "PRICEMAT",
        languages: &["fi"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "HIPERGEOM.ELOSZLÁS",
        canonical: "HYPGEOMDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HIPERHIVATKOZÁS",
        canonical: "HYPERLINK",
        languages: &["hu"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HIPERLIGAÇÃO",
        canonical: "HYPERLINK",
        languages: &["pt"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HIPERLINK",
        canonical: "HYPERLINK",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HIPERVINCULO",
        canonical: "HYPERLINK",
        languages: &["es"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HIPERŁĄCZE",
        canonical: "HYPERLINK",
        languages: &["pl"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "HIPGEOM.ELOSZLÁS",
        canonical: "HYPGEOM.DIST",
        languages: &["hu"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "HITTA",
        canonical: "FIND",
        languages: &["sv"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "HITTAB",
        canonical: "FINDB",
        languages: &["sv"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "HIÁNYZIK",
        canonical: "NA",
        languages: &["hu"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "HLEDAT",
        canonical: "SEARCH",
        languages: &["cs"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "HODINA",
        canonical: "HOUR",
        languages: &["cs"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "HODNOTA",
        canonical: "VALUE",
        languages: &["cs"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "HODNOTA.NA.TEXT",
        canonical: "TEXT",
        languages: &["cs"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "HOJA",
        canonical: "SHEET",
        languages: &["es"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "HOJAS",
        canonical: "SHEETS",
        languages: &["es"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "HOJE",
        canonical: "TODAY",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "HOL.VAN",
        canonical: "MATCH",
        languages: &["hu"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "HOOFDLETTERS",
        canonical: "UPPER",
        languages: &["nl"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "HOR.STAPELEN",
        canonical: "HSTACK",
        languages: &["nl"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "HORA",
        canonical: "HOUR",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "HORANUMERO",
        canonical: "TIMEVALUE",
        languages: &["es"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "HORIZ.ZOEKEN",
        canonical: "HLOOKUP",
        languages: &["nl"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "HOSSZ",
        canonical: "LEN",
        languages: &["hu"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "HOSSZ2",
        canonical: "LENB",
        languages: &["hu"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "HOY",
        canonical: "TODAY",
        languages: &["es"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "HOZAM",
        canonical: "YIELD",
        languages: &["hu"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "HOZAM.LEJÁRAT",
        canonical: "YIELDMAT",
        languages: &["hu"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "HOZAM.LESZÁM",
        canonical: "YIELDDISC",
        languages: &["hu"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "HPINO",
        canonical: "HSTACK",
        languages: &["fi"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "HSTAK",
        canonical: "HSTACK",
        languages: &["da"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "HSTAKK",
        canonical: "HSTACK",
        languages: &["nb"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "HTAHDEĞER",
        canonical: "TBILLPRICE",
        languages: &["tr"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "HTAHEŞ",
        canonical: "TBILLEQ",
        languages: &["tr"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "HTAHÖDEME",
        canonical: "TBILLYIELD",
        languages: &["tr"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "HVIS",
        canonical: "IF",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "HVIS.FEJL",
        canonical: "IFERROR",
        languages: &["da"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "HVIS.IT",
        canonical: "IFNA",
        languages: &["nb"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "HVIS.SETT",
        canonical: "IFS",
        languages: &["nb"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "HVISER",
        canonical: "IFS",
        languages: &["da"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "HVISFEIL",
        canonical: "IFERROR",
        languages: &["nb"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "HVISIT",
        canonical: "IFNA",
        languages: &["da"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "HW",
        canonical: "PV",
        languages: &["nl"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "HYPERGEO.VERD",
        canonical: "HYPGEOMDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "HYPERGEOM.JAKAUMA",
        canonical: "HYPGEOMDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "HYPERGEOM_JAKAUMA",
        canonical: "HYPGEOM.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HYPERKOBLING",
        canonical: "HYPERLINK",
        languages: &["nb"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HYPERLINKKI",
        canonical: "HYPERLINK",
        languages: &["fi"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HYPERLÄNK",
        canonical: "HYPERLINK",
        languages: &["sv"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "HYPERTEXTOVÝ.ODKAZ",
        canonical: "HYPERLINK",
        languages: &["cs"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "HYPGEO.FORDELING",
        canonical: "HYPGEOM.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "HYPGEOFORDELING",
        canonical: "HYPGEOMDIST",
        languages: &["da"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "HYPGEOM.FORDELING",
        canonical: "HYPGEOMDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "HYPGEOM.FORDELING.N",
        canonical: "HYPGEOM.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "HYPGEOM.VERD",
        canonical: "HYPGEOM.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "HYPGEOM.VERT",
        canonical: "HYPGEOM.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "HYPGEOMVERT",
        canonical: "HYPGEOMDIST",
        languages: &["de"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "HYPPIGST",
        canonical: "MODE",
        languages: &["da"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "HYPPIGST.ENKELT",
        canonical: "MODE.SNGL",
        languages: &["da"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "HYPPIGST.FLERE",
        canonical: "MODE.MULT",
        languages: &["da"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "HÄUFIGKEIT",
        canonical: "FREQUENCY",
        languages: &["de"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "HÉT.NAPJA",
        canonical: "WEEKDAY",
        languages: &["hu"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "HÉT.SZÁMA",
        canonical: "WEEKNUM",
        languages: &["hu"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "HÓNAP",
        canonical: "MONTH",
        languages: &["hu"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "HÓNAP.UTOLSÓ.NAP",
        canonical: "EOMONTH",
        languages: &["hu"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "HÖGER",
        canonical: "RIGHT",
        languages: &["sv"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "HÖGERB",
        canonical: "RIGHTB",
        languages: &["sv"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "HØJRE",
        canonical: "RIGHT",
        languages: &["da"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "HØJREB",
        canonical: "RIGHTB",
        languages: &["da"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "HÜCRE",
        canonical: "CELL",
        languages: &["tr"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "HİPERGEOM.DAĞ",
        canonical: "HYPGEOM.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "HİPERGEOMDAĞ",
        canonical: "HYPGEOMDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "IA",
        canonical: "IRR",
        languages: &["da"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "IBET",
        canonical: "IPMT",
        languages: &["nl"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "IDAG",
        canonical: "TODAY",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "IDENTICO",
        canonical: "EXACT",
        languages: &["it"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "IDENTISCH",
        canonical: "EXACT",
        languages: &["de"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "IDŐ",
        canonical: "TIME",
        languages: &["hu"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "IDŐSZAKI.KAMAT",
        canonical: "ACCRINT",
        languages: &["hu"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "IDŐÉRTÉK",
        canonical: "TIMEVALUE",
        languages: &["hu"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "IGAZ",
        canonical: "TRUE",
        languages: &["hu"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "IGUAL",
        canonical: "EXACT",
        languages: &["es"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "IKKE",
        canonical: "NOT",
        languages: &["nb"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "IKKE.TILGÆNGELIG",
        canonical: "NA",
        languages: &["da"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "IKV",
        canonical: "IRR",
        languages: &["de"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "ILE.LICZB",
        canonical: "COUNT",
        languages: &["pl"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "ILE.NIEPUSTYCH",
        canonical: "COUNTA",
        languages: &["pl"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "ILE.WIERSZY",
        canonical: "ROWS",
        languages: &["pl"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "ILOCZYN",
        canonical: "PRODUCT",
        languages: &["pl"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "ILOCZYN.LICZB.ZESP",
        canonical: "IMPRODUCT",
        languages: &["pl"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "ILORAZ.LICZB.ZESP",
        canonical: "IMDIV",
        languages: &["pl"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "IM.ABS",
        canonical: "IMABS",
        languages: &["es"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "IM.ANGULO",
        canonical: "IMARGUMENT",
        languages: &["es"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "IM.CONJUGADA",
        canonical: "IMCONJUGATE",
        languages: &["es"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "IM.COS",
        canonical: "IMCOS",
        languages: &["es"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "IM.COSH",
        canonical: "IMCOSH",
        languages: &["es"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "IM.CSC",
        canonical: "IMCSC",
        languages: &["es"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "IM.CSCH",
        canonical: "IMCSCH",
        languages: &["es"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "IM.DIV",
        canonical: "IMDIV",
        languages: &["es"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "IM.EXP",
        canonical: "IMEXP",
        languages: &["es"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "IM.LN",
        canonical: "IMLN",
        languages: &["es"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "IM.LOG10",
        canonical: "IMLOG10",
        languages: &["es"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "IM.LOG2",
        canonical: "IMLOG2",
        languages: &["es"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "IM.POT",
        canonical: "IMPOWER",
        languages: &["es"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "IM.PRODUCT",
        canonical: "IMPRODUCT",
        languages: &["es"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "IM.RAIZ2",
        canonical: "IMSQRT",
        languages: &["es"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "IM.REAL",
        canonical: "IMREAL",
        languages: &["es"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "IM.SEC",
        canonical: "IMSEC",
        languages: &["es"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "IM.SECH",
        canonical: "IMSECH",
        languages: &["es"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "IM.SENO",
        canonical: "IMSIN",
        languages: &["es"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "IM.SENOH",
        canonical: "IMSINH",
        languages: &["es"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "IM.SUM",
        canonical: "IMSUM",
        languages: &["es"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "IM.SUSTR",
        canonical: "IMSUB",
        languages: &["es"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "IM.TAN",
        canonical: "IMTAN",
        languages: &["es"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "IMAGABS",
        canonical: "IMABS",
        languages: &["da"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "IMAGARGUMENT",
        canonical: "IMARGUMENT",
        languages: &["da"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "IMAGCOS",
        canonical: "IMCOS",
        languages: &["da"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "IMAGCOSH",
        canonical: "IMCOSH",
        languages: &["da"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "IMAGCOT",
        canonical: "IMCOT",
        languages: &["da"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "IMAGCSC",
        canonical: "IMCSC",
        languages: &["da"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "IMAGCSCH",
        canonical: "IMCSCH",
        languages: &["da"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "IMAGDIV",
        canonical: "IMDIV",
        languages: &["da"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "IMAGEKSP",
        canonical: "IMEXP",
        languages: &["da"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "IMAGINARIO",
        canonical: "IMAGINARY",
        languages: &["es"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "IMAGINÁRIO",
        canonical: "IMAGINARY",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "IMAGINÄR",
        canonical: "IMAGINARY",
        languages: &["sv"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "IMAGINÄRTEIL",
        canonical: "IMAGINARY",
        languages: &["de"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "IMAGINÆR",
        canonical: "IMAGINARY",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "IMAGKONJUGERE",
        canonical: "IMCONJUGATE",
        languages: &["da"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "IMAGKVROD",
        canonical: "IMSQRT",
        languages: &["da"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "IMAGLN",
        canonical: "IMLN",
        languages: &["da"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "IMAGLOG10",
        canonical: "IMLOG10",
        languages: &["da"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "IMAGLOG2",
        canonical: "IMLOG2",
        languages: &["da"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "IMAGPOTENS",
        canonical: "IMPOWER",
        languages: &["da"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "IMAGPRODUKT",
        canonical: "IMPRODUCT",
        languages: &["da"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "IMAGREELT",
        canonical: "IMREAL",
        languages: &["da"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "IMAGSEC",
        canonical: "IMSEC",
        languages: &["da"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "IMAGSECH",
        canonical: "IMSECH",
        languages: &["da"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "IMAGSIN",
        canonical: "IMSIN",
        languages: &["da"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "IMAGSINH",
        canonical: "IMSINH",
        languages: &["da"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "IMAGSUB",
        canonical: "IMSUB",
        languages: &["da"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "IMAGSUM",
        canonical: "IMSUM",
        languages: &["da"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "IMAGTAN",
        canonical: "IMTAN",
        languages: &["da"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "IMAPOTENZ",
        canonical: "IMPOWER",
        languages: &["de"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "IMARG",
        canonical: "IMARGUMENT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "IMCONJ",
        canonical: "IMCONJUGATE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "IMCOSEC",
        canonical: "IMCSC",
        languages: &["de", "pt-BR"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "IMCOSECH",
        canonical: "IMCSCH",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "IMCOSECHYP",
        canonical: "IMCSCH",
        languages: &["de"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "IMCOSHYP",
        canonical: "IMCOSH",
        languages: &["de"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "IMDIFF",
        canonical: "IMSUB",
        languages: &["sv"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "IMEKSP",
        canonical: "IMEXP",
        languages: &["nb"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "IMEUPPHÖJT",
        canonical: "IMEXP",
        languages: &["sv"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "IMKONJUGAT",
        canonical: "IMCONJUGATE",
        languages: &["sv"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "IMKONJUGERT",
        canonical: "IMCONJUGATE",
        languages: &["nb"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "IMKONJUGIERTE",
        canonical: "IMCONJUGATE",
        languages: &["de"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "IMOPPHØY",
        canonical: "IMPOWER",
        languages: &["nb"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "IMPAIR",
        canonical: "ODD",
        languages: &["fr"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "IMPORTARDATOSDINAMICOS",
        canonical: "GETPIVOTDATA",
        languages: &["es"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "IMPOT",
        canonical: "IMPOWER",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "IMPROD",
        canonical: "IMPRODUCT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "IMPRODUKT",
        canonical: "IMPRODUCT",
        languages: &["de", "nb", "sv"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "IMRAIZ",
        canonical: "IMSQRT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "IMREALTEIL",
        canonical: "IMREAL",
        languages: &["de"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "IMREELL",
        canonical: "IMREAL",
        languages: &["nb"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "IMROT",
        canonical: "IMSQRT",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "IMSECHYP",
        canonical: "IMSECH",
        languages: &["de"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "IMSEK",
        canonical: "IMSEC",
        languages: &["sv"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "IMSEKH",
        canonical: "IMSECH",
        languages: &["sv"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "IMSENH",
        canonical: "IMSINH",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "IMSENO",
        canonical: "IMSIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "IMSENOH",
        canonical: "IMSINH",
        languages: &["pt"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "IMSINHYP",
        canonical: "IMSINH",
        languages: &["de"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "IMSOMA",
        canonical: "IMSUM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "IMSUBTR",
        canonical: "IMSUB",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "IMSUMME",
        canonical: "IMSUM",
        languages: &["de"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "IMSUMMER",
        canonical: "IMSUM",
        languages: &["nb"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "IMWURZEL",
        canonical: "IMSQRT",
        languages: &["de"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "INC.PERCENT.RANGO",
        canonical: "PERCENTRANK.INC",
        languages: &["it"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "INC.PERCENTILE",
        canonical: "PERCENTILE.INC",
        languages: &["it"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "INC.QUARTILE",
        canonical: "QUARTILE.INC",
        languages: &["it"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "INCLINAÇÃO",
        canonical: "SLOPE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/index-function
    LocalizedFunctionAlias {
        localized: "INDEKS",
        canonical: "INDEX",
        languages: &["da", "nb", "pl"],
    },
    // MS: excel/functions/index-function
    LocalizedFunctionAlias {
        localized: "INDEKSI",
        canonical: "INDEX",
        languages: &["fi"],
    },
    // MS: excel/functions/index-function
    LocalizedFunctionAlias {
        localized: "INDICE",
        canonical: "INDEX",
        languages: &["es", "it"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "INDIRECTO",
        canonical: "INDIRECT",
        languages: &["es"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "INDIREKT",
        canonical: "INDIRECT",
        languages: &["de", "hu", "sv"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "INDIREKTE",
        canonical: "INDIRECT",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "INDIRETO",
        canonical: "INDIRECT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "INDIRETTO",
        canonical: "INDIRECT",
        languages: &["it"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "INDIRIZZO",
        canonical: "ADDRESS",
        languages: &["it"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "INFO.DATI.TAB.PIVOT",
        canonical: "GETPIVOTDATA",
        languages: &["it"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "INFODADOSTABELADINÂMICA",
        canonical: "GETPIVOTDATA",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "INFORMATIONS",
        canonical: "INFO",
        languages: &["fr"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "INFORMAÇÃO",
        canonical: "INFO",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "INFÓ",
        canonical: "INFO",
        languages: &["hu"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "INICIAL.MAIÚSCULA",
        canonical: "PROPER",
        languages: &["pt"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "INT.ACUM",
        canonical: "ACCRINT",
        languages: &["es"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "INT.ACUM.V",
        canonical: "ACCRINTM",
        languages: &["es"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "INT.CONFIANÇA",
        canonical: "CONFIDENCE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "INT.CONFIANÇA.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "INT.CONFIANÇA.T",
        canonical: "CONFIDENCE.T",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "INT.CUMUL",
        canonical: "CUMIPMT",
        languages: &["it"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "INT.EFECTIVO",
        canonical: "EFFECT",
        languages: &["es"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "INT.MATURATO.PER",
        canonical: "ACCRINT",
        languages: &["it"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "INT.MATURATO.SCAD",
        canonical: "ACCRINTM",
        languages: &["it"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "INT.PAGO.DIR",
        canonical: "ISPMT",
        languages: &["es"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "INTEGER",
        canonical: "INT",
        languages: &["nl"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "INTERCEPÇÃO",
        canonical: "INTERCEPT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "INTERCETTA",
        canonical: "INTERCEPT",
        languages: &["it"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "INTERESSE.RATA",
        canonical: "ISPMT",
        languages: &["it"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "INTERESSI",
        canonical: "IPMT",
        languages: &["it"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "INTERET.ACC",
        canonical: "ACCRINT",
        languages: &["fr"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "INTERET.ACC.MAT",
        canonical: "ACCRINTM",
        languages: &["fr"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "INTERN.RENTE",
        canonical: "XIRR",
        languages: &["da"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "INTERSECCION.EJE",
        canonical: "INTERCEPT",
        languages: &["es"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "INTERV.DISTR.BINOM",
        canonical: "BINOM.DIST.RANGE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "INTERVAL",
        canonical: "FREQUENCY",
        languages: &["nl"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "INTERVALLE.CONFIANCE",
        canonical: "CONFIDENCE",
        languages: &["fr"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "INTERVALLE.CONFIANCE.NORMAL",
        canonical: "CONFIDENCE.NORM",
        languages: &["fr"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "INTERVALLE.CONFIANCE.STUDENT",
        canonical: "CONFIDENCE.T",
        languages: &["fr"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "INTERVALLO.DISTRIB.BINOM.N.",
        canonical: "BINOM.DIST.RANGE",
        languages: &["it"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "INTERVALO.CONFIANZA",
        canonical: "CONFIDENCE",
        languages: &["es"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "INTERVALO.CONFIANZA.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["es"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "INTERVALO.CONFIANZA.T",
        canonical: "CONFIDENCE.T",
        languages: &["es"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "INTPER",
        canonical: "IPMT",
        languages: &["fr"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "INV.BETA",
        canonical: "BETA.INV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "INV.BETA",
        canonical: "BETAINV",
        languages: &["it"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "INV.BETA.N",
        canonical: "BETA.INV",
        languages: &["it"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "INV.BINOM",
        canonical: "BINOM.INV",
        languages: &["es", "it", "pt", "pt-BR"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "INV.CHI",
        canonical: "CHIINV",
        languages: &["it", "pt"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "INV.CHI.QUAD",
        canonical: "CHISQ.INV",
        languages: &["it"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INV.CHI.QUAD.DS",
        canonical: "CHISQ.INV.RT",
        languages: &["it"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "INV.CHICUAD",
        canonical: "CHISQ.INV",
        languages: &["es"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INV.CHICUAD.CD",
        canonical: "CHISQ.INV.RT",
        languages: &["es"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "INV.CHIQ",
        canonical: "CHISQ.INV",
        languages: &["pt"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INV.CHIQ.DIR",
        canonical: "CHISQ.INV.RT",
        languages: &["pt"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "INV.F",
        canonical: "F.INV",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "INV.F",
        canonical: "FINV",
        languages: &["it"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INV.F.CD",
        canonical: "F.INV.RT",
        languages: &["es", "pt-BR"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INV.F.DIR",
        canonical: "F.INV.RT",
        languages: &["pt"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INV.F.DS",
        canonical: "F.INV.RT",
        languages: &["it"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "INV.FISHER",
        canonical: "FISHERINV",
        languages: &["it"],
    },
    // MS: excel/functions/gamma-inv-function
    LocalizedFunctionAlias {
        localized: "INV.GAMA",
        canonical: "GAMMA.INV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "INV.GAMMA",
        canonical: "GAMMAINV",
        languages: &["it"],
    },
    // MS: excel/functions/gamma-inv-function
    LocalizedFunctionAlias {
        localized: "INV.GAMMA.N",
        canonical: "GAMMA.INV",
        languages: &["it"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "INV.LOGNORM",
        canonical: "LOGINV",
        languages: &["it"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "INV.LOGNORM",
        canonical: "LOGNORM.INV",
        languages: &["es"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "INV.LOGNORM.N",
        canonical: "LOGNORM.INV",
        languages: &["it"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "INV.LOGNORMAL",
        canonical: "LOGNORM.INV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "INV.NORM",
        canonical: "NORM.INV",
        languages: &["es"],
    },
    // MS: excel/functions/norminv-function
    LocalizedFunctionAlias {
        localized: "INV.NORM",
        canonical: "NORMINV",
        languages: &["it", "pt", "pt-BR"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "INV.NORM.ESTAND",
        canonical: "NORM.S.INV",
        languages: &["es"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "INV.NORM.N",
        canonical: "NORM.INV",
        languages: &["it", "pt-BR"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "INV.NORM.S",
        canonical: "NORM.S.INV",
        languages: &["it"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "INV.NORM.ST",
        canonical: "NORMSINV",
        languages: &["it"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "INV.NORMAL",
        canonical: "NORM.INV",
        languages: &["pt"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "INV.NORMALLOG",
        canonical: "LOGNORM.INV",
        languages: &["pt"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "INV.NORMP",
        canonical: "NORMSINV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "INV.NORMP.N",
        canonical: "NORM.S.INV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "INV.QUI",
        canonical: "CHIINV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "INV.QUIQUA",
        canonical: "CHISQ.INV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INV.QUIQUA.CD",
        canonical: "CHISQ.INV.RT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "INV.S.NORM",
        canonical: "NORM.S.INV",
        languages: &["pt"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "INV.T",
        canonical: "T.INV",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "INV.T",
        canonical: "TINV",
        languages: &["it"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "INV.T.2C",
        canonical: "T.INV.2T",
        languages: &["es", "pt"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "INV.T.2T",
        canonical: "T.INV.2T",
        languages: &["it"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "INV.T.BC",
        canonical: "T.INV.2T",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "INVERS.BETA.FORDELING",
        canonical: "BETAINV",
        languages: &["nb"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "INVERS.KJI.FORDELING",
        canonical: "CHIINV",
        languages: &["nb"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "INVERSE.LOI.F",
        canonical: "FINV",
        languages: &["fr"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "INVERSE.LOI.F.DROITE",
        canonical: "F.INV.RT",
        languages: &["fr"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "INVERSE.LOI.F.N",
        canonical: "F.INV",
        languages: &["fr"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "INVERSEMAT",
        canonical: "MINVERSE",
        languages: &["fr", "nl"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.BÉTA",
        canonical: "BETAINV",
        languages: &["hu"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.F",
        canonical: "FINV",
        languages: &["hu"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.FISHER",
        canonical: "FISHERINV",
        languages: &["hu"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.GAMMA",
        canonical: "GAMMAINV",
        languages: &["hu"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.KHI",
        canonical: "CHIINV",
        languages: &["hu"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.LOG.ELOSZLÁS",
        canonical: "LOGINV",
        languages: &["hu"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "INVERZ.MÁTRIX",
        canonical: "MINVERSE",
        languages: &["hu"],
    },
    // MS: excel/functions/norminv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.NORM",
        canonical: "NORMINV",
        languages: &["hu"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.STNORM",
        canonical: "NORMSINV",
        languages: &["hu"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "INVERZ.T",
        canonical: "TINV",
        languages: &["hu"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "INVERZE",
        canonical: "MINVERSE",
        languages: &["cs"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "INVF",
        canonical: "F.INV",
        languages: &["it"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "INVF",
        canonical: "FINV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "INVGAMA",
        canonical: "GAMMAINV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "INVLOG",
        canonical: "LOGINV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "INVT",
        canonical: "T.INV",
        languages: &["it"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "INVT",
        canonical: "TINV",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "IPGTO",
        canonical: "IPMT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "IR",
        canonical: "IRR",
        languages: &["nb", "nl", "sv"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "IR.SCHEMA",
        canonical: "XIRR",
        languages: &["nl"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "IS.EVEN",
        canonical: "ISEVEN",
        languages: &["nl"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "IS.ONEVEN",
        canonical: "ISODD",
        languages: &["nl"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "ISBET",
        canonical: "ISPMT",
        languages: &["nl"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ISFORMULE",
        canonical: "ISFORMULA",
        languages: &["nl"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.AFRONDEN.BOVEN",
        canonical: "ISO.CEILING",
        languages: &["nl"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.ARROTONDA.ECCESSO",
        canonical: "ISO.CEILING",
        languages: &["it"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.AVRUND.GJELDENDE.MULTIPLUM",
        canonical: "ISO.CEILING",
        languages: &["nb"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISO.HÉT.SZÁMA",
        canonical: "ISOWEEKNUM",
        languages: &["hu"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.LOFT",
        canonical: "ISO.CEILING",
        languages: &["da"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISO.NUM.DE.SEMANA",
        canonical: "ISOWEEKNUM",
        languages: &["es"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISO.NUM.TYG",
        canonical: "ISOWEEKNUM",
        languages: &["pl"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.OBERGRENZE",
        canonical: "ISO.CEILING",
        languages: &["de"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.PLAFON",
        canonical: "ISO.CEILING",
        languages: &["hu"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.PLAFOND",
        canonical: "ISO.CEILING",
        languages: &["fr"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.PYÖRISTÄ.KERR.YLÖS",
        canonical: "ISO.CEILING",
        languages: &["fi"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.RUNDA.UPP",
        canonical: "ISO.CEILING",
        languages: &["sv"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.TAVAN",
        canonical: "ISO.CEILING",
        languages: &["tr"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.TETO",
        canonical: "ISO.CEILING",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISO.WEEKNUMMER",
        canonical: "ISOWEEKNUM",
        languages: &["nl"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.ZAOKR.W.GÓRĘ",
        canonical: "ISO.CEILING",
        languages: &["pl"],
    },
    // MS: excel/functions/iso-ceiling-function
    LocalizedFunctionAlias {
        localized: "ISO.ОКРВВЕРХ",
        canonical: "ISO.CEILING",
        languages: &["ru"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISOHAFTASAY",
        canonical: "ISOWEEKNUM",
        languages: &["tr"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISOKALENDERWOCHE",
        canonical: "ISOWEEKNUM",
        languages: &["de"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "ISOT",
        canonical: "UPPER",
        languages: &["fi"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISOUGE.NR",
        canonical: "ISOWEEKNUM",
        languages: &["da"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISOUKENR",
        canonical: "ISOWEEKNUM",
        languages: &["nb"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "ISOVECKONR",
        canonical: "ISOWEEKNUM",
        languages: &["sv"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ISTFORMEL",
        canonical: "ISFORMULA",
        languages: &["de"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ISTGERADE",
        canonical: "ISEVEN",
        languages: &["de"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ISTUNGERADE",
        canonical: "ISODD",
        languages: &["de"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "IT",
        canonical: "NA",
        languages: &["nb"],
    },
    // MS: excel/functions/abs-function
    LocalizedFunctionAlias {
        localized: "ITSEISARVO",
        canonical: "ABS",
        languages: &["fi"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "IZQUIERDA",
        canonical: "LEFT",
        languages: &["es"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "IZQUIERDAB",
        canonical: "LEFTB",
        languages: &["es"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "JA",
        canonical: "AND",
        languages: &["fi"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "JAAR",
        canonical: "YEAR",
        languages: &["nl"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "JAAR.DEEL",
        canonical: "YEARFRAC",
        languages: &["nl"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "JAHR",
        canonical: "YEAR",
        languages: &["de"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "JAKAUMAN.VINOUS",
        canonical: "SKEW",
        languages: &["fi"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "JAKAUMAN.VINOUS.POP",
        canonical: "SKEW.P",
        languages: &["fi"],
    },
    // MS: excel/functions/mod-function
    LocalizedFunctionAlias {
        localized: "JAKOJ",
        canonical: "MOD",
        languages: &["fi"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "JBÉ",
        canonical: "FV",
        languages: &["hu"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "JERARQUIA",
        canonical: "RANK",
        languages: &["es"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "JERARQUIA.EQV",
        canonical: "RANK.EQ",
        languages: &["es"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "JERARQUIA.MEDIA",
        canonical: "RANK.AVG",
        languages: &["es"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "JETZT",
        canonical: "NOW",
        languages: &["de"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "JEUCUBE",
        canonical: "CUBESET",
        languages: &["fr"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "JEŻELI",
        canonical: "IF",
        languages: &["pl"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "JEŻELI.BŁĄD",
        canonical: "IFERROR",
        languages: &["pl"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "JEŻELI.ND",
        canonical: "IFNA",
        languages: &["pl"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "JOBB",
        canonical: "RIGHT",
        languages: &["hu"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "JOBB2",
        canonical: "RIGHTB",
        languages: &["hu"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "JOINDRE.TEXTE",
        canonical: "TEXTJOIN",
        languages: &["fr"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "JOS",
        canonical: "IF",
        languages: &["fi"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "JOSPUUTTUU",
        canonical: "IFNA",
        languages: &["fi"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "JOSS",
        canonical: "IFS",
        languages: &["fi"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "JOSVIRHE",
        canonical: "IFERROR",
        languages: &["fi"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "JOUR",
        canonical: "DAY",
        languages: &["fr"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "JOURS",
        canonical: "DAYS",
        languages: &["fr"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "JOURS360",
        canonical: "DAYS360",
        languages: &["fr"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "JOURSEM",
        canonical: "WEEKDAY",
        languages: &["fr"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "JUNTARH",
        canonical: "HSTACK",
        languages: &["pt"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "JUNTARV",
        canonical: "VSTACK",
        languages: &["pt"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "JUROSACUM",
        canonical: "ACCRINT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "JUROSACUMV",
        canonical: "ACCRINTM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "JÄMN",
        canonical: "EVEN",
        languages: &["sv"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "K.ESIMO.MAYOR",
        canonical: "LARGE",
        languages: &["es"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "K.ESIMO.MENOR",
        canonical: "SMALL",
        languages: &["es"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "KAAVA.TEKSTI",
        canonical: "FORMULATEXT",
        languages: &["fi"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "KALENDERWOCHE",
        canonical: "WEEKNUM",
        languages: &["de"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "KALK.DÁTUM",
        canonical: "EDATE",
        languages: &["hu"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "KALK.MUNKANAP",
        canonical: "WORKDAY",
        languages: &["hu"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "KALK.MUNKANAP.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["hu"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "KAMATRÁTA",
        canonical: "INTRATE",
        languages: &["hu"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "KAMATÉRZ",
        canonical: "DURATION",
        languages: &["hu"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "KAMATÉRZ.PER",
        canonical: "PDURATION",
        languages: &["hu"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "KANS",
        canonical: "PROB",
        languages: &["nl"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "KAPOTT",
        canonical: "RECEIVED",
        languages: &["hu"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "KAPZ",
        canonical: "PPMT",
        languages: &["de"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "KARAKTER",
        canonical: "CHAR",
        languages: &["hu"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "KAREKÖK",
        canonical: "SQRT",
        languages: &["tr"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "KAREKÖKPİ",
        canonical: "SQRTPI",
        languages: &["tr"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "KARMAŞIK",
        canonical: "COMPLEX",
        languages: &["tr"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "KASVU",
        canonical: "GROWTH",
        languages: &["fi"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "KATKAISE",
        canonical: "TRUNC",
        languages: &["fi"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "KAYDIR",
        canonical: "OFFSET",
        languages: &["tr"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "KAÇINCI",
        canonical: "MATCH",
        languages: &["tr"],
    },
    // MS: excel/functions/dbcs-function
    LocalizedFunctionAlias {
        localized: "KBKK",
        canonical: "DBCS",
        languages: &["hu"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "KCS2",
        canonical: "DB",
        languages: &["hu"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "KCSA",
        canonical: "DDB",
        languages: &["hu"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "KDYŽ",
        canonical: "IF",
        languages: &["cs"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "KEREK.FEL",
        canonical: "ROUNDUP",
        languages: &["hu"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "KEREK.LE",
        canonical: "ROUNDDOWN",
        languages: &["hu"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "KEREKÍTÉS",
        canonical: "ROUND",
        languages: &["hu"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "KERES",
        canonical: "LOOKUP",
        languages: &["hu"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "KERTOMA",
        canonical: "FACT",
        languages: &["fi"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "KERTOMA.OSA",
        canonical: "FACTDOUBLE",
        languages: &["fi"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "KERTYNYT.KORKO",
        canonical: "ACCRINT",
        languages: &["fi"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "KERTYNYT.KORKO.LOPUSSA",
        canonical: "ACCRINTM",
        languages: &["fi"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "KESKIARVO",
        canonical: "AVERAGE",
        languages: &["fi"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "KESKIARVO.GEOM",
        canonical: "GEOMEAN",
        languages: &["fi"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "KESKIARVO.HARM",
        canonical: "HARMEAN",
        languages: &["fi"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "KESKIARVO.JOS",
        canonical: "AVERAGEIF",
        languages: &["fi"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "KESKIARVO.JOS.JOUKKO",
        canonical: "AVERAGEIFS",
        languages: &["fi"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "KESKIARVO.TASATTU",
        canonical: "TRIMMEAN",
        languages: &["fi"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "KESKIARVOA",
        canonical: "AVERAGEA",
        languages: &["fi"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "KESKIHAJONTA",
        canonical: "STDEV",
        languages: &["fi"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "KESKIHAJONTA.P",
        canonical: "STDEV.P",
        languages: &["fi"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "KESKIHAJONTA.S",
        canonical: "STDEV.S",
        languages: &["fi"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "KESKIHAJONTAA",
        canonical: "STDEVA",
        languages: &["fi"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "KESKIHAJONTAP",
        canonical: "STDEVP",
        languages: &["fi"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "KESKIHAJONTAPA",
        canonical: "STDEVPA",
        languages: &["fi"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "KESKIPOIKKEAMA",
        canonical: "AVEDEV",
        languages: &["fi"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "KESKIVIRHE",
        canonical: "STEYX",
        languages: &["fi"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "KESMENOKTASI",
        canonical: "INTERCEPT",
        languages: &["tr"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "KESTO",
        canonical: "DURATION",
        languages: &["fi"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "KESTO.JAKSO",
        canonical: "PDURATION",
        languages: &["fi"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "KESTO.MUUNN",
        canonical: "MDURATION",
        languages: &["fi"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "KETJUTA",
        canonical: "CONCATENATE",
        languages: &["fi"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "KGRÖSSTE",
        canonical: "LARGE",
        languages: &["de"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "KGV",
        canonical: "LCM",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "KHI.ELOSZLÁS",
        canonical: "CHIDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "KHI.PRÓBA",
        canonical: "CHITEST",
        languages: &["hu"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "KHIDEUX.INVERSE",
        canonical: "CHIINV",
        languages: &["fr"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "KHINÉGYZET.ELOSZLÁS",
        canonical: "CHISQ.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "KHINÉGYZET.ELOSZLÁS.JOBB",
        canonical: "CHISQ.DIST.RT",
        languages: &["hu"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "KHINÉGYZET.INVERZ",
        canonical: "CHISQ.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "KHINÉGYZET.INVERZ.JOBB",
        canonical: "CHISQ.INV.RT",
        languages: &["hu"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "KHINÉGYZET.PRÓBA",
        canonical: "CHISQ.TEST",
        languages: &["hu"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "KICSI",
        canonical: "SMALL",
        languages: &["hu"],
    },
    // MS: excel/functions/choosecols-function
    LocalizedFunctionAlias {
        localized: "KIES.KOLOMMEN",
        canonical: "CHOOSECOLS",
        languages: &["nl"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "KIEZEN",
        canonical: "CHOOSE",
        languages: &["nl"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "KIINTEÄ",
        canonical: "FIXED",
        languages: &["fi"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "KIMETSZ",
        canonical: "TRIM",
        languages: &["hu"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "KIMUTATÁSADATOT.VESZ",
        canonical: "GETPIVOTDATA",
        languages: &["hu"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "KIRP",
        canonical: "TRIM",
        languages: &["tr"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "KIRPORTALAMA",
        canonical: "TRIMMEAN",
        languages: &["tr"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "KISBETŰ",
        canonical: "LOWER",
        languages: &["hu"],
    },
    // MS: excel/functions/exp-function
    LocalizedFunctionAlias {
        localized: "KITEVŐ",
        canonical: "EXP",
        languages: &["hu"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "KJED.SAMMEN",
        canonical: "CONCAT",
        languages: &["nb"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "KJEDE.SAMMEN",
        canonical: "CONCATENATE",
        languages: &["nb"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "KJEGY.EGYENÉRT",
        canonical: "TBILLEQ",
        languages: &["hu"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "KJEGY.HOZAM",
        canonical: "TBILLYIELD",
        languages: &["hu"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "KJEGY.ÁR",
        canonical: "TBILLPRICE",
        languages: &["hu"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "KJI.FORDELING",
        canonical: "CHIDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "KJI.TEST",
        canonical: "CHITEST",
        languages: &["nb"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "KJIKVADRAT.FORDELING",
        canonical: "CHISQ.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "KJIKVADRAT.FORDELING.H",
        canonical: "CHISQ.DIST.RT",
        languages: &["nb"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "KJIKVADRAT.INV",
        canonical: "CHISQ.INV",
        languages: &["nb"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "KJIKVADRAT.INV.H",
        canonical: "CHISQ.INV.RT",
        languages: &["nb"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "KJIKVADRAT.TEST",
        canonical: "CHISQ.TEST",
        languages: &["nb"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "KJÉ",
        canonical: "FVSCHEDULE",
        languages: &["hu"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "KKLEINSTE",
        canonical: "SMALL",
        languages: &["de"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "KLEIN",
        canonical: "LOWER",
        languages: &["de"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "KLEINE.LETTERS",
        canonical: "LOWER",
        languages: &["nl"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "KLEINSTE",
        canonical: "SMALL",
        languages: &["nl"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "KOCKA.FŐTELJMUT",
        canonical: "CUBEKPIMEMBER",
        languages: &["hu"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "KOCKA.HALM",
        canonical: "CUBESET",
        languages: &["hu"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "KOCKA.HALM.DB",
        canonical: "CUBESETCOUNT",
        languages: &["hu"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "KOCKA.HALM.ELEM",
        canonical: "CUBERANKEDMEMBER",
        languages: &["hu"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "KOCKA.TAG",
        canonical: "CUBEMEMBER",
        languages: &["hu"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "KOCKA.TAG.TUL",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["hu"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "KOCKA.ÉRTÉK",
        canonical: "CUBEVALUE",
        languages: &["hu"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "KOD",
        canonical: "CODE",
        languages: &["pl", "sv", "tr"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "KODAWEBBADRESS",
        canonical: "ENCODEURL",
        languages: &["sv"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "KODE",
        canonical: "CODE",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "KOKONAISLUKU",
        canonical: "INT",
        languages: &["fi"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "KOLOM",
        canonical: "COLUMN",
        languages: &["nl"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "KOLOMMEN",
        canonical: "COLUMNS",
        languages: &["nl"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "KOLONNE",
        canonical: "COLUMN",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "KOLONNER",
        canonical: "COLUMNS",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "KOLUMN",
        canonical: "COLUMN",
        languages: &["sv"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "KOLUMNER",
        canonical: "COLUMNS",
        languages: &["sv"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBIN",
        canonical: "COMBIN",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "KOMBINA",
        canonical: "COMBINA",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBINAATIO",
        canonical: "COMBIN",
        languages: &["fi"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "KOMBINAATIOA",
        canonical: "COMBINA",
        languages: &["fi"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBINACE",
        canonical: "COMBIN",
        languages: &["cs"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBINACJE",
        canonical: "COMBIN",
        languages: &["pl"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "KOMBINACJE.A",
        canonical: "COMBINA",
        languages: &["pl"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBINASJON",
        canonical: "COMBIN",
        languages: &["nb"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "KOMBINASJONA",
        canonical: "COMBINA",
        languages: &["nb"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBINATIONEN",
        canonical: "COMBIN",
        languages: &["de"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "KOMBINATIONEN2",
        canonical: "COMBINA",
        languages: &["de"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBINÁCIÓK",
        canonical: "COMBIN",
        languages: &["hu"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "KOMBINÁCIÓK.ISM",
        canonical: "COMBINA",
        languages: &["hu"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "KOMBİNASYON",
        canonical: "COMBIN",
        languages: &["tr"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "KOMBİNASYONA",
        canonical: "COMBINA",
        languages: &["tr"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "KOMP.FUNKCJA.BŁ",
        canonical: "ERFC",
        languages: &["pl"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "KOMP.FUNKCJA.BŁ.DOKŁ",
        canonical: "ERFC.PRECISE",
        languages: &["pl"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKS",
        canonical: "COMPLEX",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI",
        canonical: "COMPLEX",
        languages: &["fi"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.ABS",
        canonical: "IMABS",
        languages: &["fi"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.ARG",
        canonical: "IMARGUMENT",
        languages: &["fi"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.COS",
        canonical: "IMCOS",
        languages: &["fi"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.COSH",
        canonical: "IMCOSH",
        languages: &["fi"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.COT",
        canonical: "IMCOT",
        languages: &["fi"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.EKSP",
        canonical: "IMEXP",
        languages: &["fi"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.EROTUS",
        canonical: "IMSUB",
        languages: &["fi"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.IMAG",
        canonical: "IMAGINARY",
        languages: &["fi"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.KONJ",
        canonical: "IMCONJUGATE",
        languages: &["fi"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.KOSEK",
        canonical: "IMCSC",
        languages: &["fi"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.KOSEKH",
        canonical: "IMCSCH",
        languages: &["fi"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.LN",
        canonical: "IMLN",
        languages: &["fi"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.LOG10",
        canonical: "IMLOG10",
        languages: &["fi"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.LOG2",
        canonical: "IMLOG2",
        languages: &["fi"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.NELIÖJ",
        canonical: "IMSQRT",
        languages: &["fi"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.OSAM",
        canonical: "IMDIV",
        languages: &["fi"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.POT",
        canonical: "IMPOWER",
        languages: &["fi"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.REAALI",
        canonical: "IMREAL",
        languages: &["fi"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.SEK",
        canonical: "IMSEC",
        languages: &["fi"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.SEKH",
        canonical: "IMSECH",
        languages: &["fi"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.SIN",
        canonical: "IMSIN",
        languages: &["fi"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.SINH",
        canonical: "IMSINH",
        languages: &["fi"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.SUM",
        canonical: "IMSUM",
        languages: &["fi"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.TAN",
        canonical: "IMTAN",
        languages: &["fi"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "KOMPLEKSI.TULO",
        canonical: "IMPRODUCT",
        languages: &["fi"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "KOMPLEX",
        canonical: "COMPLEX",
        languages: &["hu", "sv"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "KOMPLEXE",
        canonical: "COMPLEX",
        languages: &["de"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "KOMÓRKA",
        canonical: "CELL",
        languages: &["pl"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "KONFIDENS",
        canonical: "CONFIDENCE",
        languages: &["nb"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "KONFIDENS.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "KONFIDENS.T",
        canonical: "CONFIDENCE.T",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "KONFIDENSINTERVAL",
        canonical: "CONFIDENCE",
        languages: &["da"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "KONFIDENST",
        canonical: "CONFIDENCE.T",
        languages: &["da"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "KONFIDENZ",
        canonical: "CONFIDENCE",
        languages: &["de"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "KONFIDENZ.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["de"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "KONFIDENZ.T",
        canonical: "CONFIDENCE.T",
        languages: &["de"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "KONVERTER",
        canonical: "CONVERT",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "KONVERTÁLÁS",
        canonical: "CONVERT",
        languages: &["hu"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "KONWERTUJ",
        canonical: "CONVERT",
        languages: &["pl"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "KOODI",
        canonical: "CODE",
        languages: &["fi"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "KOOSTE",
        canonical: "AGGREGATE",
        languages: &["fi"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "KORELASYON",
        canonical: "CORREL",
        languages: &["tr"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "KORKO",
        canonical: "RATE",
        languages: &["fi"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "KORKO.ARVOPAPERI",
        canonical: "INTRATE",
        languages: &["fi"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "KORKO.EFEKT",
        canonical: "EFFECT",
        languages: &["fi"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "KORKO.VUOSI",
        canonical: "NOMINAL",
        languages: &["fi"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "KORKOPÄIVÄ.EDELLINEN",
        canonical: "COUPPCD",
        languages: &["fi"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "KORKOPÄIVÄ.JAKSOT",
        canonical: "COUPNUM",
        languages: &["fi"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "KORKOPÄIVÄ.SEURAAVA",
        canonical: "COUPNCD",
        languages: &["fi"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "KORKOPÄIVÄT",
        canonical: "COUPDAYS",
        languages: &["fi"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "KORKOPÄIVÄT.ALUSTA",
        canonical: "COUPDAYBS",
        languages: &["fi"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "KORKOPÄIVÄT.SEURAAVA",
        canonical: "COUPDAYSNC",
        languages: &["fi"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "KORREL",
        canonical: "CORREL",
        languages: &["de", "hu", "sv"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "KORRELAATIO",
        canonical: "CORREL",
        languages: &["fi"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "KORRELASJON",
        canonical: "CORREL",
        languages: &["nb"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "KORRELATION",
        canonical: "CORREL",
        languages: &["da"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "KORVAA",
        canonical: "REPLACE",
        languages: &["fi"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "KORVAAB",
        canonical: "REPLACEB",
        languages: &["fi"],
    },
    // MS: excel/functions/csc-function
    LocalizedFunctionAlias {
        localized: "KOSEK",
        canonical: "CSC",
        languages: &["fi"],
    },
    // MS: excel/functions/csch-function
    LocalizedFunctionAlias {
        localized: "KOSEKH",
        canonical: "CSCH",
        languages: &["fi"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "KOVAR",
        canonical: "COVAR",
        languages: &["de", "hu", "sv"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "KOVARIANCIA.M",
        canonical: "COVARIANCE.S",
        languages: &["hu"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "KOVARIANCIA.S",
        canonical: "COVARIANCE.P",
        languages: &["hu"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "KOVARIANS",
        canonical: "COVAR",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "KOVARIANS.P",
        canonical: "COVARIANCE.P",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "KOVARIANS.S",
        canonical: "COVARIANCE.S",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "KOVARIANSSI",
        canonical: "COVAR",
        languages: &["fi"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "KOVARIANSSI.P",
        canonical: "COVARIANCE.P",
        languages: &["fi"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "KOVARIANSSI.S",
        canonical: "COVARIANCE.S",
        languages: &["fi"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "KOVARIANZ.P",
        canonical: "COVARIANCE.P",
        languages: &["de"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "KOVARIANZ.S",
        canonical: "COVARIANCE.S",
        languages: &["de"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "KOVARYANS",
        canonical: "COVAR",
        languages: &["tr"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "KOVARYANS.P",
        canonical: "COVARIANCE.P",
        languages: &["tr"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "KOVARYANS.S",
        canonical: "COVARIANCE.S",
        languages: &["tr"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "KOWARIANCJA",
        canonical: "COVAR",
        languages: &["pl"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "KOWARIANCJA.POPUL",
        canonical: "COVARIANCE.P",
        languages: &["pl"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "KOWARIANCJA.PRÓBKI",
        canonical: "COVARIANCE.S",
        languages: &["pl"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "KR",
        canonical: "DOLLAR",
        languages: &["da"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "KR.BRØK",
        canonical: "DOLLARFR",
        languages: &["da"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "KR.DECIMAL",
        canonical: "DOLLARDE",
        languages: &["da"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "KRITBINOM",
        canonical: "CRITBINOM",
        languages: &["da", "de", "hu"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "KRİTİKBİNOM",
        canonical: "CRITBINOM",
        languages: &["tr"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "KUBE.KPI.MEDLEM",
        canonical: "CUBEKPIMEMBER",
        languages: &["da"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "KUBEKPIMEDLEM",
        canonical: "CUBEKPIMEMBER",
        languages: &["nb"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "KUBEMEDLEM",
        canonical: "CUBEMEMBER",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "KUBEMEDLEM.EGENSKAB",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["da"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "KUBEMEDLEMEGENSKAP",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["nb"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "KUBERANGERET.MEDLEM",
        canonical: "CUBERANKEDMEMBER",
        languages: &["da"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "KUBERANGERTMEDLEM",
        canonical: "CUBERANKEDMEMBER",
        languages: &["nb"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "KUBESETT",
        canonical: "CUBESET",
        languages: &["nb"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "KUBESETTANTALL",
        canonical: "CUBESETCOUNT",
        languages: &["nb"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "KUBESÆT",
        canonical: "CUBESET",
        languages: &["da"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "KUBESÆT.ANTAL",
        canonical: "CUBESETCOUNT",
        languages: &["da"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "KUBEVERDI",
        canonical: "CUBEVALUE",
        languages: &["nb"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "KUBEVÆRDI",
        canonical: "CUBEVALUE",
        languages: &["da"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "KUBKPIMEDLEM",
        canonical: "CUBEKPIMEMBER",
        languages: &["sv"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "KUBMEDLEM",
        canonical: "CUBEMEMBER",
        languages: &["sv"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "KUBMEDLEMSEGENSKAP",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["sv"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "KUBRANGORDNADMEDLEM",
        canonical: "CUBERANKEDMEMBER",
        languages: &["sv"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "KUBUSGERANGSCHIKTLID",
        canonical: "CUBERANKEDMEMBER",
        languages: &["nl"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "KUBUSKPILID",
        canonical: "CUBEKPIMEMBER",
        languages: &["nl"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "KUBUSLID",
        canonical: "CUBEMEMBER",
        languages: &["nl"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "KUBUSLIDEIGENSCHAP",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["nl"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "KUBUSSET",
        canonical: "CUBESET",
        languages: &["nl"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "KUBUSSETAANTAL",
        canonical: "CUBESETCOUNT",
        languages: &["nl"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "KUBUSWAARDE",
        canonical: "CUBEVALUE",
        languages: &["nl"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "KUBVÄRDE",
        canonical: "CUBEVALUE",
        languages: &["sv"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "KULMAKERROIN",
        canonical: "SLOPE",
        languages: &["fi"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "KUMKAPITAL",
        canonical: "CUMPRINC",
        languages: &["de"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "KUMPRIS",
        canonical: "CUMPRINC",
        languages: &["sv"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "KUMZINSZ",
        canonical: "CUMIPMT",
        languages: &["de"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "KUPANT",
        canonical: "COUPNUM",
        languages: &["sv"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "KUPDAGB",
        canonical: "COUPDAYS",
        languages: &["sv"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "KUPDAGBB",
        canonical: "COUPDAYBS",
        languages: &["sv"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "KUPDAGNK",
        canonical: "COUPDAYSNC",
        languages: &["sv"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "KUPFKD",
        canonical: "COUPPCD",
        languages: &["sv"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "KUPNKD",
        canonical: "COUPNCD",
        languages: &["sv"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "KUPONBETALINGER",
        canonical: "COUPNUM",
        languages: &["da"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "KUPONDAG.FORRIGE",
        canonical: "COUPPCD",
        languages: &["da"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "KUPONDAG.NÆSTE",
        canonical: "COUPNCD",
        languages: &["da"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "KUPONDAGE.A",
        canonical: "COUPDAYS",
        languages: &["da"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "KUPONDAGE.ANK",
        canonical: "COUPDAYSNC",
        languages: &["da"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "KUPONDAGE.SA",
        canonical: "COUPDAYBS",
        languages: &["da"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "KUPONGÜN",
        canonical: "COUPDAYS",
        languages: &["tr"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "KUPONGÜNBD",
        canonical: "COUPDAYBS",
        languages: &["tr"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "KUPONGÜNDSK",
        canonical: "COUPDAYSNC",
        languages: &["tr"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "KUPONGÜNSKT",
        canonical: "COUPNCD",
        languages: &["tr"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "KUPONGÜNÖKT",
        canonical: "COUPPCD",
        languages: &["tr"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "KUPONSAYI",
        canonical: "COUPNUM",
        languages: &["tr"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "KURS",
        canonical: "PRICE",
        languages: &["da", "de"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "KURS.DISKONTO",
        canonical: "PRICEDISC",
        languages: &["da"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "KURS.UDLØB",
        canonical: "PRICEMAT",
        languages: &["da"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "KURSDISAGIO",
        canonical: "PRICEDISC",
        languages: &["de"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "KURSFÄLLIG",
        canonical: "PRICEMAT",
        languages: &["de"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "KURTOSIS",
        canonical: "KURT",
        languages: &["fr", "nl"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "KURTOZA",
        canonical: "KURT",
        languages: &["pl"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "KURVE",
        canonical: "LOGEST",
        languages: &["nb"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "KUUKAUSI",
        canonical: "MONTH",
        languages: &["fi"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "KUUKAUSI.LOPPU",
        canonical: "EOMONTH",
        languages: &["fi"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "KUUTIOJOUKKO",
        canonical: "CUBESET",
        languages: &["fi"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "KUUTIOJOUKKOJENMÄÄRÄ",
        canonical: "CUBESETCOUNT",
        languages: &["fi"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "KUUTIOKPIJÄSEN",
        canonical: "CUBEKPIMEMBER",
        languages: &["fi"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "KUUTIONARVO",
        canonical: "CUBEVALUE",
        languages: &["fi"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "KUUTIONJÄSEN",
        canonical: "CUBEMEMBER",
        languages: &["fi"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "KUUTIONJÄSENENOMINAISUUS",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["fi"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "KUUTIONLUOKITELTUJÄSEN",
        canonical: "CUBERANKEDMEMBER",
        languages: &["fi"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "KUVAUS",
        canonical: "INFO",
        languages: &["fi"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "KUVVET",
        canonical: "POWER",
        languages: &["tr"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "KVADAVV",
        canonical: "DEVSQ",
        languages: &["sv"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "KVARTIL",
        canonical: "QUARTILE",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "KVARTIL.EKS",
        canonical: "QUARTILE.EXC",
        languages: &["nb"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "KVARTIL.INK",
        canonical: "QUARTILE.INC",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "KVARTIL.MEDTAG",
        canonical: "QUARTILE.INC",
        languages: &["da"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "KVARTIL.UDELAD",
        canonical: "QUARTILE.EXC",
        languages: &["da"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "KVARTILIS",
        canonical: "QUARTILE",
        languages: &["hu"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "KVARTILIS.KIZÁR",
        canonical: "QUARTILE.EXC",
        languages: &["hu"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "KVARTILIS.TARTALMAZ",
        canonical: "QUARTILE.INC",
        languages: &["hu"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "KVOT",
        canonical: "QUOTIENT",
        languages: &["sv"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "KVOTIENT",
        canonical: "QUOTIENT",
        languages: &["nb"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "KVROD",
        canonical: "SQRT",
        languages: &["da"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "KVRODPI",
        canonical: "SQRTPI",
        languages: &["da"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "KVÓCIENS",
        canonical: "QUOTIENT",
        languages: &["hu"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "KWADRATENSOM",
        canonical: "SUMSQ",
        languages: &["nl"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "KWARTIEL",
        canonical: "QUARTILE",
        languages: &["nl"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "KWARTIEL.EXC",
        canonical: "QUARTILE.EXC",
        languages: &["nl"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "KWARTIEL.INC",
        canonical: "QUARTILE.INC",
        languages: &["nl"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "KWARTYL",
        canonical: "QUARTILE",
        languages: &["pl"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "KWARTYL.PRZEDZ.OTW",
        canonical: "QUARTILE.EXC",
        languages: &["pl"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "KWARTYL.PRZEDZ.ZAMK",
        canonical: "QUARTILE.INC",
        languages: &["pl"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "KWOTA",
        canonical: "DOLLAR",
        languages: &["pl"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "KWOTA.WYKUP",
        canonical: "RECEIVED",
        languages: &["pl"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "KYUVARLA",
        canonical: "MROUND",
        languages: &["tr"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "KÄY.LÄPI",
        canonical: "SEARCH",
        languages: &["fi"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "KÄY.LÄPIB",
        canonical: "SEARCHB",
        languages: &["fi"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "KÉPLET",
        canonical: "ISFORMULA",
        languages: &["hu"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "KÉPLETSZÖVEG",
        canonical: "FORMULATEXT",
        languages: &["hu"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.ABSZ",
        canonical: "IMABS",
        languages: &["hu"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.ARGUMENT",
        canonical: "IMARGUMENT",
        languages: &["hu"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.COS",
        canonical: "IMCOS",
        languages: &["hu"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.COSH",
        canonical: "IMCOSH",
        languages: &["hu"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.COT",
        canonical: "IMCOT",
        languages: &["hu"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.CSC",
        canonical: "IMCSC",
        languages: &["hu"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.CSCH",
        canonical: "IMCSCH",
        languages: &["hu"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.EXP",
        canonical: "IMEXP",
        languages: &["hu"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.GYÖK",
        canonical: "IMSQRT",
        languages: &["hu"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.HATV",
        canonical: "IMPOWER",
        languages: &["hu"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.HÁNYAD",
        canonical: "IMDIV",
        languages: &["hu"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.KONJUGÁLT",
        canonical: "IMCONJUGATE",
        languages: &["hu"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.KÜL",
        canonical: "IMSUB",
        languages: &["hu"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.LN",
        canonical: "IMLN",
        languages: &["hu"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.LOG10",
        canonical: "IMLOG10",
        languages: &["hu"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.LOG2",
        canonical: "IMLOG2",
        languages: &["hu"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.SEC",
        canonical: "IMSEC",
        languages: &["hu"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.SECH",
        canonical: "IMSECH",
        languages: &["hu"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.SIN",
        canonical: "IMSIN",
        languages: &["hu"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.SINH",
        canonical: "IMSINH",
        languages: &["hu"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.SZORZAT",
        canonical: "IMPRODUCT",
        languages: &["hu"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.TAN",
        canonical: "IMTAN",
        languages: &["hu"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.VALÓS",
        canonical: "IMREAL",
        languages: &["hu"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "KÉPZ.ÖSSZEG",
        canonical: "IMSUM",
        languages: &["hu"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "KÉPZETES",
        canonical: "IMAGINARY",
        languages: &["hu"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "KÓD",
        canonical: "CODE",
        languages: &["cs", "hu"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "KÖPRÜ",
        canonical: "HYPERLINK",
        languages: &["tr"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "KÖZÉP",
        canonical: "MID",
        languages: &["hu"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "KÖZÉP2",
        canonical: "MIDB",
        languages: &["hu"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "KÜPDEĞERİ",
        canonical: "CUBEVALUE",
        languages: &["tr"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "KÜPKPIÜYESİ",
        canonical: "CUBEKPIMEMBER",
        languages: &["tr"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "KÜPKÜMESAYISI",
        canonical: "CUBESETCOUNT",
        languages: &["tr"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "KÜPKÜMESİ",
        canonical: "CUBESET",
        languages: &["tr"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "KÜPÜYESİ",
        canonical: "CUBEMEMBER",
        languages: &["tr"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "KÜPÜYEÖZELLİĞİ",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["tr"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "KÜRZEN",
        canonical: "TRUNC",
        languages: &["de"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "KÜSZÖBNÉL.NAGYOBB",
        canonical: "GESTEP",
        languages: &["hu"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "KÜÇÜK",
        canonical: "SMALL",
        languages: &["tr"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "KÜÇÜKHARF",
        canonical: "LOWER",
        languages: &["tr"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "KČ",
        canonical: "DOLLAR",
        languages: &["cs"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "KİKARE.DAĞ",
        canonical: "CHISQ.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "KİKARE.DAĞ.SAĞK",
        canonical: "CHISQ.DIST.RT",
        languages: &["tr"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "KİKARE.TERS",
        canonical: "CHISQ.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "KİKARE.TERS.SAĞK",
        canonical: "CHISQ.INV.RT",
        languages: &["tr"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "KİKARE.TEST",
        canonical: "CHISQ.TEST",
        languages: &["tr"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "KİKAREDAĞ",
        canonical: "CHIDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "KİKARETERS",
        canonical: "CHIINV",
        languages: &["tr"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "KİKARETEST",
        canonical: "CHITEST",
        languages: &["tr"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "LA",
        canonical: "SLN",
        languages: &["da"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "LAATSTE.DAG",
        canonical: "EOMONTH",
        languages: &["nl"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "LAP",
        canonical: "SHEET",
        languages: &["hu"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "LAPOK",
        canonical: "SHEETS",
        languages: &["hu"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LARGO",
        canonical: "LEN",
        languages: &["es"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LARGOB",
        canonical: "LENB",
        languages: &["es"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "LASKE",
        canonical: "COUNT",
        languages: &["fi"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "LASKE.A",
        canonical: "COUNTA",
        languages: &["fi"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "LASKE.JOS.JOUKKO",
        canonical: "COUNTIFS",
        languages: &["fi"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "LASKE.TYHJÄT",
        canonical: "COUNTBLANK",
        languages: &["fi"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "LCSA",
        canonical: "SLN",
        languages: &["hu"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "LEIKKAUSPISTE",
        canonical: "INTERCEPT",
        languages: &["fi"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "LEJÁRATI.KAMAT",
        canonical: "ACCRINTM",
        languages: &["hu"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LENGTE",
        canonical: "LEN",
        languages: &["nl"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LENGTEB",
        canonical: "LENB",
        languages: &["nl"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "LESZÁM",
        canonical: "DISC",
        languages: &["hu"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "LETAKOLUMN",
        canonical: "HLOOKUP",
        languages: &["sv"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "LETARAD",
        canonical: "VLOOKUP",
        languages: &["sv"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "LETAUPP",
        canonical: "LOOKUP",
        languages: &["sv"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "LETRA.DE.TES.EQV.A.BONO",
        canonical: "TBILLEQ",
        languages: &["es"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "LETRA.DE.TES.PRECIO",
        canonical: "TBILLPRICE",
        languages: &["es"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "LETRA.DE.TES.RENDTO",
        canonical: "TBILLYIELD",
        languages: &["es"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "LEWY",
        canonical: "LEFT",
        languages: &["pl"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "LEWYB",
        canonical: "LEFTB",
        languages: &["pl"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "LIA",
        canonical: "SLN",
        languages: &["de"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "LIBERA",
        canonical: "CLEAN",
        languages: &["it"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "LICZ.PUSTE",
        canonical: "COUNTBLANK",
        languages: &["pl"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "LICZ.WARUNKI",
        canonical: "COUNTIFS",
        languages: &["pl"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "LICZBA.CAŁK",
        canonical: "TRUNC",
        languages: &["pl"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "LICZBA.KOLUMN",
        canonical: "COLUMNS",
        languages: &["pl"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "LICZBA.ZESP",
        canonical: "COMPLEX",
        languages: &["pl"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "LICZNIK.MODUŁÓW.ZESTAWU",
        canonical: "CUBESETCOUNT",
        languages: &["pl"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "LIEN_HYPERTEXTE",
        canonical: "HYPERLINK",
        languages: &["fr"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "LIGE",
        canonical: "EVEN",
        languages: &["da"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "LIGNE",
        canonical: "ROW",
        languages: &["fr"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "LIGNES",
        canonical: "ROWS",
        languages: &["fr"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "LIJNSCH",
        canonical: "LINEST",
        languages: &["nl"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "LIMPARB",
        canonical: "CLEAN",
        languages: &["pt"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "LIMPIAR",
        canonical: "CLEAN",
        languages: &["es"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "LIN",
        canonical: "ROW",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "LIN.AFSCHR",
        canonical: "SLN",
        languages: &["nl"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "LIN.ILL",
        canonical: "LINEST",
        languages: &["hu"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "LINAVS",
        canonical: "SLN",
        languages: &["nb"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "LINKS",
        canonical: "LEFT",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "LINKSB",
        canonical: "LEFTB",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "LINREGR",
        canonical: "LINEST",
        languages: &["da", "fi"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "LINREGRESE",
        canonical: "LINEST",
        languages: &["cs"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "LINS",
        canonical: "ROWS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "LINTREND",
        canonical: "TREND",
        languages: &["cs"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "LIREDONNEESTABCROISDYNAMIQUE",
        canonical: "GETPIVOTDATA",
        languages: &["fr"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "LITERY.MAŁE",
        canonical: "LOWER",
        languages: &["pl"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "LITERY.WIELKIE",
        canonical: "UPPER",
        languages: &["pl"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "LKO",
        canonical: "GCD",
        languages: &["hu"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "LKT",
        canonical: "LCM",
        languages: &["hu"],
    },
    // MS: excel/functions/gammaln-function
    LocalizedFunctionAlias {
        localized: "LN.GAMMA",
        canonical: "GAMMALN",
        languages: &["it"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "LN.GAMMA.PRECISA",
        canonical: "GAMMALN.PRECISE",
        languages: &["it"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "LN.LICZBY.ZESP",
        canonical: "IMLN",
        languages: &["pl"],
    },
    // MS: excel/functions/gammaln-function
    LocalizedFunctionAlias {
        localized: "LNGAMA",
        canonical: "GAMMALN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "LNGAMA.PRECISO",
        canonical: "GAMMALN.PRECISE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/gammaln-function
    LocalizedFunctionAlias {
        localized: "LNGAMMA",
        canonical: "GAMMALN",
        languages: &["fr"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "LNGAMMA.PRECIS",
        canonical: "GAMMALN.PRECISE",
        languages: &["fr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "LOCALIZAR",
        canonical: "FIND",
        languages: &["pt"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "LOCALIZAR",
        canonical: "SEARCH",
        languages: &["pt-BR"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "LOCALIZARB",
        canonical: "FINDB",
        languages: &["pt"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "LOCALIZARB",
        canonical: "SEARCHB",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "LOFT.MAT",
        canonical: "CEILING.MATH",
        languages: &["da"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "LOFT.PRECISE",
        canonical: "CEILING.PRECISE",
        languages: &["da"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOG.ELOSZLÁS",
        canonical: "LOGNORMDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "LOG.ILL",
        canonical: "LOGEST",
        languages: &["hu"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "LOG.NORM.INV",
        canonical: "LOGINV",
        languages: &["nl"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOG.NORM.VERD",
        canonical: "LOGNORMDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "LOG10.LICZBY.ZESP",
        canonical: "IMLOG10",
        languages: &["pl"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "LOG2.LICZBY.ZESP",
        canonical: "IMLOG2",
        languages: &["pl"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "LOGLINREGRESE",
        canonical: "LOGEST",
        languages: &["cs"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "LOGLINTREND",
        canonical: "GROWTH",
        languages: &["cs"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.DAĞ",
        canonical: "LOGNORM.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.ELOSZLÁS",
        canonical: "LOGNORM.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.FORDELING",
        canonical: "LOGNORM.DIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.FÖRD",
        canonical: "LOGNORM.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.INVERZ",
        canonical: "LOGNORM.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.JAKAUMA",
        canonical: "LOGNORMDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.JAKAUMA.KÄÄNT",
        canonical: "LOGINV",
        languages: &["fi"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.KÄÄNT",
        canonical: "LOGNORM.INV",
        languages: &["fi"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.TERS",
        canonical: "LOGNORM.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.VERD",
        canonical: "LOGNORM.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM.VERT",
        canonical: "LOGNORM.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOGNORMDAĞ",
        canonical: "LOGNORMDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOGNORMFORD",
        canonical: "LOGNORMDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOGNORMFORDELING",
        canonical: "LOGNORMDIST",
        languages: &["da"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOGNORMFÖRD",
        canonical: "LOGNORMDIST",
        languages: &["sv"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOGNORMVERT",
        canonical: "LOGNORMDIST",
        languages: &["de"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOGNORM_JAKAUMA",
        canonical: "LOGNORM.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "LOGREG",
        canonical: "LOGEST",
        languages: &["fr"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "LOGREGR",
        canonical: "LOGEST",
        languages: &["da", "fi"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "LOGSCH",
        canonical: "LOGEST",
        languages: &["nl"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "LOGTERS",
        canonical: "LOGINV",
        languages: &["tr"],
    },
    // MS: excel/functions/log-function
    LocalizedFunctionAlias {
        localized: "LOGZ",
        canonical: "LOG",
        languages: &["cs"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "LOI.BETA",
        canonical: "BETADIST",
        languages: &["fr"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.BETA.N",
        canonical: "BETA.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "LOI.BINOMIALE",
        canonical: "BINOMDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "LOI.BINOMIALE.INVERSE",
        canonical: "BINOM.INV",
        languages: &["fr"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.BINOMIALE.N",
        canonical: "BINOM.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "LOI.BINOMIALE.NEG",
        canonical: "NEGBINOMDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "LOI.BINOMIALE.SERIE",
        canonical: "BINOM.DIST.RANGE",
        languages: &["fr"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "LOI.EXPONENTIELLE",
        canonical: "EXPONDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.EXPONENTIELLE.N",
        canonical: "EXPON.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "LOI.F",
        canonical: "FDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "LOI.F.DROITE",
        canonical: "F.DIST.RT",
        languages: &["fr"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.F.N",
        canonical: "F.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "LOI.GAMMA",
        canonical: "GAMMADIST",
        languages: &["fr"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "LOI.GAMMA.INVERSE",
        canonical: "GAMMAINV",
        languages: &["fr"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.GAMMA.N",
        canonical: "GAMMA.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "LOI.HYPERGEOMETRIQUE",
        canonical: "HYPGEOMDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.HYPERGEOMETRIQUE.N",
        canonical: "HYPGEOM.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "LOI.KHIDEUX",
        canonical: "CHIDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "LOI.KHIDEUX.DROITE",
        canonical: "CHISQ.DIST.RT",
        languages: &["fr"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "LOI.KHIDEUX.INVERSE",
        canonical: "CHISQ.INV",
        languages: &["fr"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "LOI.KHIDEUX.INVERSE.DROITE",
        canonical: "CHISQ.INV.RT",
        languages: &["fr"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.KHIDEUX.N",
        canonical: "CHISQ.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "LOI.LOGNORMALE",
        canonical: "LOGNORMDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "LOI.LOGNORMALE.INVERSE",
        canonical: "LOGINV",
        languages: &["fr"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "LOI.LOGNORMALE.INVERSE.N",
        canonical: "LOGNORM.INV",
        languages: &["fr"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.LOGNORMALE.N",
        canonical: "LOGNORM.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "LOI.NORMALE",
        canonical: "NORMDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "LOI.NORMALE.INVERSE.N",
        canonical: "NORM.INV",
        languages: &["fr"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.NORMALE.N",
        canonical: "NORM.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "LOI.NORMALE.STANDARD",
        canonical: "NORMSDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "LOI.NORMALE.STANDARD.INVERSE",
        canonical: "NORMSINV",
        languages: &["fr"],
    },
    // MS: excel/functions/poisson-function
    LocalizedFunctionAlias {
        localized: "LOI.POISSON",
        canonical: "POISSON",
        languages: &["fr"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.POISSON.N",
        canonical: "POISSON.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "LOI.STUDENT",
        canonical: "TDIST",
        languages: &["fr"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "LOI.STUDENT.BILATERALE",
        canonical: "T.DIST.2T",
        languages: &["fr"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "LOI.STUDENT.DROITE",
        canonical: "T.DIST.RT",
        languages: &["fr"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "LOI.STUDENT.INVERSE",
        canonical: "TINV",
        languages: &["fr"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "LOI.STUDENT.INVERSE.BILATERALE",
        canonical: "T.INV.2T",
        languages: &["fr"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "LOI.STUDENT.INVERSE.N",
        canonical: "T.INV",
        languages: &["fr"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.STUDENT.N",
        canonical: "T.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/weibull-function
    LocalizedFunctionAlias {
        localized: "LOI.WEIBULL",
        canonical: "WEIBULL",
        languages: &["fr"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "LOI.WEIBULL.N",
        canonical: "WEIBULL.DIST",
        languages: &["fr"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "LOPSLAG",
        canonical: "VLOOKUP",
        languages: &["da"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "LOS",
        canonical: "RAND",
        languages: &["pl"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "LOS.ZAKR",
        canonical: "RANDBETWEEN",
        languages: &["pl"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "LOT",
        canonical: "LOGEST",
        languages: &["tr"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "LRÉSZLETKAMAT",
        canonical: "ISPMT",
        languages: &["hu"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "LUB",
        canonical: "OR",
        languages: &["pl"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "LUCRO",
        canonical: "YIELD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "LUCRODESC",
        canonical: "YIELDDISC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "LUCROPRIMINC",
        canonical: "ODDFYIELD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "LUCROVENC",
        canonical: "YIELDMAT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "LUCROÚLTINC",
        canonical: "ODDLYIELD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LUNGB",
        canonical: "LENB",
        languages: &["it"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LUNGHEZZA",
        canonical: "LEN",
        languages: &["it"],
    },
    // MS: excel/functions/ln-function
    LocalizedFunctionAlias {
        localized: "LUONNLOG",
        canonical: "LN",
        languages: &["fi"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "LUOTTAMUSVÄLI",
        canonical: "CONFIDENCE",
        languages: &["fi"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "LUOTTAMUSVÄLI.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["fi"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "LUOTTAMUSVÄLI.T",
        canonical: "CONFIDENCE.T",
        languages: &["fi"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "LUTNING",
        canonical: "SLOPE",
        languages: &["sv"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LÄNGD",
        canonical: "LEN",
        languages: &["sv"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LÄNGDB",
        canonical: "LENB",
        languages: &["sv"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LÄNGE",
        canonical: "LEN",
        languages: &["de"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LÄNGEB",
        canonical: "LENB",
        languages: &["de"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LÆNGDE",
        canonical: "LEN",
        languages: &["da"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "LÆNGDEB",
        canonical: "LENB",
        languages: &["da"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "LÖPTID",
        canonical: "DURATION",
        languages: &["sv"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "LİRA",
        canonical: "DOLLAR",
        languages: &["tr"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "LİRAKES",
        canonical: "DOLLARFR",
        languages: &["tr"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "LİRAON",
        canonical: "DOLLARDE",
        languages: &["tr"],
    },
    // MS: excel/functions/t-function
    LocalizedFunctionAlias {
        localized: "M",
        canonical: "T",
        languages: &["tr"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "M.C.D",
        canonical: "GCD",
        languages: &["es"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "M.C.M",
        canonical: "LCM",
        languages: &["es"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "M.UNIDAD",
        canonical: "MUNIT",
        languages: &["es"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "MA",
        canonical: "TODAY",
        languages: &["hu"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MAAND",
        canonical: "MONTH",
        languages: &["nl"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "MACHT",
        canonical: "POWER",
        languages: &["nl"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "MACIERZ.ILOCZYN",
        canonical: "MMULT",
        languages: &["pl"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "MACIERZ.JEDNOSTKOWA",
        canonical: "MUNIT",
        languages: &["pl"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MACIERZ.ODW",
        canonical: "MINVERSE",
        languages: &["pl"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "MAD",
        canonical: "AVEDEV",
        languages: &["da"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "MAINTENANT",
        canonical: "NOW",
        languages: &["fr"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "MAIOR",
        canonical: "LARGE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "MAIUSC",
        canonical: "UPPER",
        languages: &["it"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "MAIUSC.INIZ",
        canonical: "PROPER",
        languages: &["it"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "MAIÚSCULA",
        canonical: "UPPER",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "MAIÚSCULAS",
        canonical: "UPPER",
        languages: &["pt"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "MAJUSCULE",
        canonical: "UPPER",
        languages: &["fr"],
    },
    // MS: excel/functions/max-function
    LocalizedFunctionAlias {
        localized: "MAK",
        canonical: "MAX",
        languages: &["tr"],
    },
    // MS: excel/functions/maxa-function
    LocalizedFunctionAlias {
        localized: "MAKA",
        canonical: "MAXA",
        languages: &["tr"],
    },
    // MS: excel/functions/max-function
    LocalizedFunctionAlias {
        localized: "MAKS",
        canonical: "MAX",
        languages: &["fi"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAKS.HVIS.SETT",
        canonical: "MAXIFS",
        languages: &["nb"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAKS.JOS",
        canonical: "MAXIFS",
        languages: &["fi"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAKS.WARUNKÓW",
        canonical: "MAXIFS",
        languages: &["pl"],
    },
    // MS: excel/functions/maxa-function
    LocalizedFunctionAlias {
        localized: "MAKSA",
        canonical: "MAXA",
        languages: &["fi", "nb"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "MAKSETTU.KORKO",
        canonical: "CUMIPMT",
        languages: &["fi"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "MAKSETTU.LYHENNYS",
        canonical: "CUMPRINC",
        languages: &["fi"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAKSHVISER",
        canonical: "MAXIFS",
        languages: &["da"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "MAKSU",
        canonical: "PMT",
        languages: &["fi"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "MALÁ",
        canonical: "LOWER",
        languages: &["cs"],
    },
    // MS: excel/functions/mod-function
    LocalizedFunctionAlias {
        localized: "MARADÉK",
        canonical: "MOD",
        languages: &["hu"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "MARRED",
        canonical: "MROUND",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "MATR.DETERM",
        canonical: "MDETERM",
        languages: &["it"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MATR.INVERSA",
        canonical: "MINVERSE",
        languages: &["it"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "MATR.PRODOTTO",
        canonical: "MMULT",
        languages: &["it"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "MATR.SOMMA.PRODOTTO",
        canonical: "SUMPRODUCT",
        languages: &["it"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "MATR.TRASPOSTA",
        canonical: "TRANSPOSE",
        languages: &["it"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "MATR.UNIT",
        canonical: "MUNIT",
        languages: &["it"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "MATRICE.UNITAIRE",
        canonical: "MUNIT",
        languages: &["fr"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "MATRIISI.TEKSTIKSI",
        canonical: "ARRAYTOTEXT",
        languages: &["fi"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "MATRISTILLTEXT",
        canonical: "ARRAYTOTEXT",
        languages: &["sv"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "MATRIXTILTEKST",
        canonical: "ARRAYTOTEXT",
        languages: &["da"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "MATRIXZUTEXT",
        canonical: "ARRAYTOTEXT",
        languages: &["de"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "MATRIZ.DETERM",
        canonical: "MDETERM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MATRIZ.INVERSA",
        canonical: "MINVERSE",
        languages: &["pt"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MATRIZ.INVERSO",
        canonical: "MINVERSE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "MATRIZ.MULT",
        canonical: "MMULT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "MATRIZATEXTO",
        canonical: "ARRAYTOTEXT",
        languages: &["es"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "MATRIZPARATEXTO",
        canonical: "ARRAYTOTEXT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "MAVRUNDA",
        canonical: "MROUND",
        languages: &["sv"],
    },
    // MS: excel/functions/maxa-function
    LocalizedFunctionAlias {
        localized: "MAX.A",
        canonical: "MAXA",
        languages: &["pl"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAX.ALS.VOORWAARDEN",
        canonical: "MAXIFS",
        languages: &["nl"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "MAX.K",
        canonical: "LARGE",
        languages: &["pl"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAX.PIÙ.SE",
        canonical: "MAXIFS",
        languages: &["it"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAX.SI",
        canonical: "MAXIFS",
        languages: &["fr"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAX.SI.CONJUNTO",
        canonical: "MAXIFS",
        languages: &["es"],
    },
    // MS: excel/functions/maxa-function
    LocalizedFunctionAlias {
        localized: "MAX.VALORI",
        canonical: "MAXA",
        languages: &["it"],
    },
    // MS: excel/functions/maxa-function
    LocalizedFunctionAlias {
        localized: "MAX2",
        canonical: "MAXA",
        languages: &["hu"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAXHA",
        canonical: "MAXIFS",
        languages: &["hu"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MAXWENNS",
        canonical: "MAXIFS",
        languages: &["de"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "MAYOR.O.IGUAL",
        canonical: "GESTEP",
        languages: &["es"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "MAYUSC",
        canonical: "UPPER",
        languages: &["es"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "MBUL",
        canonical: "SEARCH",
        languages: &["tr"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "MCD",
        canonical: "GCD",
        languages: &["it"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "MCM",
        canonical: "LCM",
        languages: &["it"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "MDC",
        canonical: "GCD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "MDET",
        canonical: "MDETERM",
        languages: &["de"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "MDURAÇÃO",
        canonical: "MDURATION",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "MED",
        canonical: "MEDIAN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "MEDEL",
        canonical: "AVERAGE",
        languages: &["sv"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "MEDEL.OM",
        canonical: "AVERAGEIF",
        languages: &["sv"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "MEDEL.OMF",
        canonical: "AVERAGEIFS",
        languages: &["sv"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "MEDELAVV",
        canonical: "AVEDEV",
        languages: &["sv"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "MEDIA",
        canonical: "AVERAGE",
        languages: &["it"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "MEDIA.ACOTADA",
        canonical: "TRIMMEAN",
        languages: &["es"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "MEDIA.ARMO",
        canonical: "HARMEAN",
        languages: &["es"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "MEDIA.ARMONICA",
        canonical: "HARMEAN",
        languages: &["it"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "MEDIA.B",
        canonical: "MIDB",
        languages: &["it"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "MEDIA.DEV",
        canonical: "AVEDEV",
        languages: &["it"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "MEDIA.GEOM",
        canonical: "GEOMEAN",
        languages: &["es"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "MEDIA.GEOMETRICA",
        canonical: "GEOMEAN",
        languages: &["it"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "MEDIA.PIÙ.SE",
        canonical: "AVERAGEIFS",
        languages: &["it"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "MEDIA.SE",
        canonical: "AVERAGEIF",
        languages: &["it"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "MEDIA.TRONCATA",
        canonical: "TRIMMEAN",
        languages: &["it"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "MEDIA.VALORI",
        canonical: "AVERAGEA",
        languages: &["it"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "MEDIAAN",
        canonical: "MEDIAN",
        languages: &["nl"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "MEDIAANI",
        canonical: "MEDIAN",
        languages: &["fi"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "MEDIANA",
        canonical: "MEDIAN",
        languages: &["es", "it", "pl"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "MEDIANE",
        canonical: "MEDIAN",
        languages: &["fr"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "MEDIÁN",
        canonical: "MEDIAN",
        languages: &["hu"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "MEETK.GEM",
        canonical: "GEOMEAN",
        languages: &["nl"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "MEGBÍZHATÓSÁG",
        canonical: "CONFIDENCE",
        languages: &["hu"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "MEGBÍZHATÓSÁG.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["hu"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "MEGBÍZHATÓSÁG.T",
        canonical: "CONFIDENCE.T",
        languages: &["hu"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "MEGTÉRÜLÉS",
        canonical: "MIRR",
        languages: &["hu"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "MEINHEIT",
        canonical: "MUNIT",
        languages: &["de"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "MEMBRECUBE",
        canonical: "CUBEMEMBER",
        languages: &["fr"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "MEMBREKPICUBE",
        canonical: "CUBEKPIMEMBER",
        languages: &["fr"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "MEMBRO.CUBO",
        canonical: "CUBEMEMBER",
        languages: &["it"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "MEMBRO.CUBO.CON.RANGO",
        canonical: "CUBERANKEDMEMBER",
        languages: &["it"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "MEMBRO.KPI.CUBO",
        canonical: "CUBEKPIMEMBER",
        languages: &["it"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "MEMBROCLASSIFICADOCUBO",
        canonical: "CUBERANKEDMEMBER",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "MEMBROCUBO",
        canonical: "CUBEMEMBER",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "MEMBROKPICUBO",
        canonical: "CUBEKPIMEMBER",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "MENGDE",
        canonical: "AGGREGATE",
        languages: &["nb"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "MENHED",
        canonical: "MUNIT",
        languages: &["da"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "MENHET",
        canonical: "MUNIT",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "MENOR",
        canonical: "SMALL",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "MEREDEKSÉG",
        canonical: "SLOPE",
        languages: &["hu"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "MERKKI",
        canonical: "CHAR",
        languages: &["fi"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MES",
        canonical: "MONTH",
        languages: &["es"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MESE",
        canonical: "MONTH",
        languages: &["it"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "METNEÇEVİR",
        canonical: "TEXT",
        languages: &["tr"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "METSZ",
        canonical: "INTERCEPT",
        languages: &["hu"],
    },
    // MS: excel/functions/textsplit-function
    LocalizedFunctionAlias {
        localized: "METİNBÖL",
        canonical: "TEXTSPLIT",
        languages: &["tr"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "METİNBİRLEŞTİR",
        canonical: "TEXTJOIN",
        languages: &["tr"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "MFM",
        canonical: "LCM",
        languages: &["nb"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "MGM",
        canonical: "LCM",
        languages: &["sv"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "MIA",
        canonical: "MIRR",
        languages: &["da"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "MIDDEL",
        canonical: "AVERAGE",
        languages: &["da"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "MIDDEL.HVIS",
        canonical: "AVERAGEIF",
        languages: &["da"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "MIDDEL.HVISER",
        canonical: "AVERAGEIFS",
        languages: &["da"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "MIDT",
        canonical: "MID",
        languages: &["da"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "MIDTB",
        canonical: "MIDB",
        languages: &["da"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "MIEMBROCUBO",
        canonical: "CUBEMEMBER",
        languages: &["es"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "MIEMBROKPICUBO",
        canonical: "CUBEKPIMEMBER",
        languages: &["es"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "MIEMBRORANGOCUBO",
        canonical: "CUBERANKEDMEMBER",
        languages: &["es"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MIESIĄC",
        canonical: "MONTH",
        languages: &["pl"],
    },
    // MS: excel/functions/mina-function
    LocalizedFunctionAlias {
        localized: "MIN.A",
        canonical: "MINA",
        languages: &["pl"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MIN.ALS.VOORWAARDEN",
        canonical: "MINIFS",
        languages: &["nl"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MIN.HVIS.SETT",
        canonical: "MINIFS",
        languages: &["nb"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "MIN.K",
        canonical: "SMALL",
        languages: &["pl"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MIN.PIÙ.SE",
        canonical: "MINIFS",
        languages: &["it"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MIN.SI",
        canonical: "MINIFS",
        languages: &["fr"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MIN.SI.CONJUNTO",
        canonical: "MINIFS",
        languages: &["es"],
    },
    // MS: excel/functions/mina-function
    LocalizedFunctionAlias {
        localized: "MIN.VALORI",
        canonical: "MINA",
        languages: &["it"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MIN.WARUNKÓW",
        canonical: "MINIFS",
        languages: &["pl"],
    },
    // MS: excel/functions/mina-function
    LocalizedFunctionAlias {
        localized: "MIN2",
        canonical: "MINA",
        languages: &["hu"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "MINDSTE",
        canonical: "SMALL",
        languages: &["da"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "MINDSTE.FÆLLES.MULTIPLUM",
        canonical: "LCM",
        languages: &["da"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MINHA",
        canonical: "MINIFS",
        languages: &["hu"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MINHVISER",
        canonical: "MINIFS",
        languages: &["da"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "MINSTA",
        canonical: "SMALL",
        languages: &["sv"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "MINUSC",
        canonical: "LOWER",
        languages: &["es", "it"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "MINUSCULE",
        canonical: "LOWER",
        languages: &["fr"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "MINUTA",
        canonical: "MINUTE",
        languages: &["cs", "pl"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "MINUTO",
        canonical: "MINUTE",
        languages: &["es", "it", "pt", "pt-BR"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "MINUTT",
        canonical: "MINUTE",
        languages: &["nb"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "MINUUT",
        canonical: "MINUTE",
        languages: &["nl"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "MINUUTIT",
        canonical: "MINUTE",
        languages: &["fi"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MINV",
        canonical: "MINVERSE",
        languages: &["de"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MINVERS",
        canonical: "MINVERSE",
        languages: &["nb"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MINVERSA",
        canonical: "MINVERSE",
        languages: &["es"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MINVERT",
        canonical: "MINVERSE",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MINWENNS",
        canonical: "MINIFS",
        languages: &["de"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "MINÚSCULA",
        canonical: "LOWER",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "MINÚSCULAS",
        canonical: "LOWER",
        languages: &["pt"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "MITTELABW",
        canonical: "AVEDEV",
        languages: &["de"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "MITTELWERT",
        canonical: "AVERAGE",
        languages: &["de"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "MITTELWERTA",
        canonical: "AVERAGEA",
        languages: &["de"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "MITTELWERTWENN",
        canonical: "AVERAGEIF",
        languages: &["de"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "MITTELWERTWENNS",
        canonical: "AVERAGEIFS",
        languages: &["de"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "MKAMATÉRZ",
        canonical: "MDURATION",
        languages: &["hu"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "MKERRO",
        canonical: "MMULT",
        languages: &["fi"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "MKÄÄNTEINEN",
        canonical: "MINVERSE",
        languages: &["fi"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "MLÖPTID",
        canonical: "MDURATION",
        languages: &["sv"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "MMC",
        canonical: "LCM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "MMÁTRIX",
        canonical: "MUNIT",
        languages: &["hu"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "MOD.MÍRA.VÝNOSNOSTI",
        canonical: "MIRR",
        languages: &["cs"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "MODA",
        canonical: "MODE",
        languages: &["es", "it", "pt"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODA.MULT",
        canonical: "MODE.MULT",
        languages: &["it"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODA.SNGL",
        canonical: "MODE.SNGL",
        languages: &["it"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODA.UNO",
        canonical: "MODE.SNGL",
        languages: &["es"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODA.VARIOS",
        canonical: "MODE.MULT",
        languages: &["es"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "MODALWERT",
        canonical: "MODE",
        languages: &["de"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODE.MULTIPLE",
        canonical: "MODE.MULT",
        languages: &["fr"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODE.SIMPLE",
        canonical: "MODE.SNGL",
        languages: &["fr"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "MODIR",
        canonical: "MIRR",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "MODO",
        canonical: "MODE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODO.MULT",
        canonical: "MODE.MULT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODO.MÚLT",
        canonical: "MODE.MULT",
        languages: &["pt"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODO.SIMPLES",
        canonical: "MODE.SNGL",
        languages: &["pt"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODO.ÚNICO",
        canonical: "MODE.SNGL",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "MODTAGET.VED.UDLØB",
        canonical: "RECEIVED",
        languages: &["da"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "MODUS",
        canonical: "MODE",
        languages: &["nb", "nl"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODUS.EINF",
        canonical: "MODE.SNGL",
        languages: &["de"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODUS.ENKELV",
        canonical: "MODE.SNGL",
        languages: &["nl"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODUS.MEERV",
        canonical: "MODE.MULT",
        languages: &["nl"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODUS.MULT",
        canonical: "MODE.MULT",
        languages: &["nb"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MODUS.SNGL",
        canonical: "MODE.SNGL",
        languages: &["nb"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MODUS.VIELF",
        canonical: "MODE.MULT",
        languages: &["de"],
    },
    // MS: excel/functions/abs-function
    LocalizedFunctionAlias {
        localized: "MODUŁ.LICZBY",
        canonical: "ABS",
        languages: &["pl"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "MODUŁ.LICZBY.ZESP",
        canonical: "IMABS",
        languages: &["pl"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "MOEDA",
        canonical: "DOLLAR",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "MOEDADEC",
        canonical: "DOLLARDE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "MOEDAFRA",
        canonical: "DOLLARFR",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MOIS",
        canonical: "MONTH",
        languages: &["fr"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "MOIS.DECALER",
        canonical: "EDATE",
        languages: &["fr"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MONAT",
        canonical: "MONTH",
        languages: &["de"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "MONATSENDE",
        canonical: "EOMONTH",
        languages: &["de"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "MONEDA",
        canonical: "DOLLAR",
        languages: &["es"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "MONEDA.DEC",
        canonical: "DOLLARDE",
        languages: &["es"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "MONEDA.FRAC",
        canonical: "DOLLARFR",
        languages: &["es"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "MOODI",
        canonical: "MODE",
        languages: &["fi"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MOODI.USEA",
        canonical: "MODE.MULT",
        languages: &["fi"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MOODI.YKSI",
        canonical: "MODE.SNGL",
        languages: &["fi"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "MOST",
        canonical: "NOW",
        languages: &["hu"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "MOTTATT.AVKAST",
        canonical: "RECEIVED",
        languages: &["nb"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "MOYENNE",
        canonical: "AVERAGE",
        languages: &["fr"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "MOYENNE.GEOMETRIQUE",
        canonical: "GEOMEAN",
        languages: &["fr"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "MOYENNE.HARMONIQUE",
        canonical: "HARMEAN",
        languages: &["fr"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "MOYENNE.RANG",
        canonical: "RANK.AVG",
        languages: &["fr"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "MOYENNE.REDUITE",
        canonical: "TRIMMEAN",
        languages: &["fr"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "MOYENNE.SI",
        canonical: "AVERAGEIF",
        languages: &["fr"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "MOYENNE.SI.ENS",
        canonical: "AVERAGEIFS",
        languages: &["fr"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "MPERC",
        canonical: "SECOND",
        languages: &["hu"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "MPRODUKT",
        canonical: "MMULT",
        languages: &["da"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "MR",
        canonical: "RRI",
        languages: &["hu"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "MRUND",
        canonical: "MROUND",
        languages: &["nb"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "MSISÄINEN",
        canonical: "MIRR",
        languages: &["fi"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "MSZORZAT",
        canonical: "MMULT",
        languages: &["hu"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "MSÜRE",
        canonical: "MDURATION",
        languages: &["tr"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "MTIR",
        canonical: "MIRR",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "MTRANS",
        canonical: "TRANSPOSE",
        languages: &["de"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "MUDAR",
        canonical: "REPLACE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "MULTINOMI",
        canonical: "MULTINOMIAL",
        languages: &["fi"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "MULTINOMIAAL",
        canonical: "MULTINOMIAL",
        languages: &["nl"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "MULTINOMIALE",
        canonical: "MULTINOMIAL",
        languages: &["fr", "it"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "MULTINOMINELL",
        canonical: "MULTINOMIAL",
        languages: &["nb"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "MULTIPLO.INFERIOR",
        canonical: "FLOOR",
        languages: &["es"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "MULTIPLO.INFERIOR.EXACTO",
        canonical: "FLOOR.PRECISE",
        languages: &["es"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "MULTIPLO.INFERIOR.MAT",
        canonical: "FLOOR.MATH",
        languages: &["es"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "MULTIPLO.SUPERIOR",
        canonical: "CEILING",
        languages: &["es"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "MULTIPLO.SUPERIOR.EXACTO",
        canonical: "CEILING.PRECISE",
        languages: &["es"],
    },
    // MS: excel/functions/abs-function
    LocalizedFunctionAlias {
        localized: "MUTLAK",
        canonical: "ABS",
        languages: &["tr"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "MUUNNA",
        canonical: "CONVERT",
        languages: &["fi"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "MVARIGHED",
        canonical: "MDURATION",
        languages: &["da"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "MVARIGHET",
        canonical: "MDURATION",
        languages: &["nb"],
    },
    // MS: excel/functions/max-function
    LocalizedFunctionAlias {
        localized: "MÁXIMO",
        canonical: "MAX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MÁXIMO.SE.S",
        canonical: "MAXIFS",
        languages: &["pt"],
    },
    // MS: excel/functions/maxa-function
    LocalizedFunctionAlias {
        localized: "MÁXIMOA",
        canonical: "MAXA",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "MÁXIMOSES",
        canonical: "MAXIFS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MÅNAD",
        canonical: "MONTH",
        languages: &["sv"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MÅNED",
        canonical: "MONTH",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "MÅNEDSSLUTT",
        canonical: "EOMONTH",
        languages: &["nb"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "MÉ",
        canonical: "PV",
        languages: &["hu"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "MÉDIA",
        canonical: "AVERAGE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "MÉDIA.GEOMÉTRICA",
        canonical: "GEOMEAN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "MÉDIA.HARMÓNICA",
        canonical: "HARMEAN",
        languages: &["pt"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "MÉDIA.HARMÔNICA",
        canonical: "HARMEAN",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "MÉDIA.INTERNA",
        canonical: "TRIMMEAN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "MÉDIA.SE",
        canonical: "AVERAGEIF",
        languages: &["pt"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "MÉDIA.SE.S",
        canonical: "AVERAGEIFS",
        languages: &["pt"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "MÉDIAA",
        canonical: "AVERAGEA",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "MÉDIASE",
        canonical: "AVERAGEIF",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "MÉDIASES",
        canonical: "AVERAGEIFS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "MÉRTANI.KÖZÉP",
        canonical: "GEOMEAN",
        languages: &["hu"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MÊS",
        canonical: "MONTH",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/min-function
    LocalizedFunctionAlias {
        localized: "MÍNIMO",
        canonical: "MIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MÍNIMO.SE.S",
        canonical: "MINIFS",
        languages: &["pt"],
    },
    // MS: excel/functions/mina-function
    LocalizedFunctionAlias {
        localized: "MÍNIMOA",
        canonical: "MINA",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "MÍNIMOSES",
        canonical: "MINIFS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "MÍRA.VÝNOSNOSTI",
        canonical: "IRR",
        languages: &["cs"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "MÓDUSZ",
        canonical: "MODE",
        languages: &["hu"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "MÓDUSZ.EGY",
        canonical: "MODE.SNGL",
        languages: &["hu"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "MÓDUSZ.TÖBB",
        canonical: "MODE.MULT",
        languages: &["hu"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "MĚSÍC",
        canonical: "MONTH",
        languages: &["cs"],
    },
    // MS: excel/functions/min-function
    LocalizedFunctionAlias {
        localized: "MİN",
        canonical: "MIN",
        languages: &["tr"],
    },
    // MS: excel/functions/mina-function
    LocalizedFunctionAlias {
        localized: "MİNA",
        canonical: "MINA",
        languages: &["tr"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "N.MINST",
        canonical: "SMALL",
        languages: &["nb"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "N.STØRST",
        canonical: "LARGE",
        languages: &["nb"],
    },
    // MS: excel/functions/tocol-function
    LocalizedFunctionAlias {
        localized: "NAAR.KOLOM",
        canonical: "TOCOL",
        languages: &["nl"],
    },
    // MS: excel/functions/torow-function
    LocalizedFunctionAlias {
        localized: "NAAR.RIJ",
        canonical: "TOROW",
        languages: &["nl"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "NACHYLENIE",
        canonical: "SLOPE",
        languages: &["pl"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "NAGY",
        canonical: "LARGE",
        languages: &["hu"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "NAGYBETŰS",
        canonical: "UPPER",
        languages: &["hu"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "NAHRADIT",
        canonical: "REPLACE",
        languages: &["cs"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "NAHRADITB",
        canonical: "REPLACEB",
        languages: &["cs"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "NAJMN.WSP.WIEL",
        canonical: "LCM",
        languages: &["pl"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "NAJW.WSP.DZIEL",
        canonical: "GCD",
        languages: &["pl"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "NAJÍT",
        canonical: "FIND",
        languages: &["cs"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "NAL.ODS",
        canonical: "ACCRINT",
        languages: &["pl"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "NAL.ODS.WYKUP",
        canonical: "ACCRINTM",
        languages: &["pl"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "NAP",
        canonical: "DAY",
        languages: &["hu"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "NAP360",
        canonical: "DAYS360",
        languages: &["hu"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "NAPOK",
        canonical: "DAYS",
        languages: &["hu"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "NB",
        canonical: "COUNT",
        languages: &["fr"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "NB",
        canonical: "NA",
        languages: &["nl"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "NB.COUPONS",
        canonical: "COUPNUM",
        languages: &["fr"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "NB.JOURS.COUPON.PREC",
        canonical: "COUPDAYBS",
        languages: &["fr"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "NB.JOURS.COUPON.SUIV",
        canonical: "COUPDAYSNC",
        languages: &["fr"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "NB.JOURS.COUPONS",
        canonical: "COUPDAYS",
        languages: &["fr"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "NB.JOURS.OUVRES",
        canonical: "NETWORKDAYS",
        languages: &["fr"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "NB.JOURS.OUVRES.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["fr"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "NB.SI.ENS",
        canonical: "COUNTIFS",
        languages: &["fr"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "NB.VIDE",
        canonical: "COUNTBLANK",
        languages: &["fr"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "NBCAR",
        canonical: "LEN",
        languages: &["fr"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NBD",
        canonical: "NPV",
        languages: &["tr"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "NBJEUCUBE",
        canonical: "CUBESETCOUNT",
        languages: &["fr"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "NBVAL",
        canonical: "COUNTA",
        languages: &["fr"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NBW",
        canonical: "NPV",
        languages: &["de"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NE",
        canonical: "NOT",
        languages: &["cs"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "NEBO",
        canonical: "OR",
        languages: &["cs"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "NEG.BINOM.VERD",
        canonical: "NEGBINOMDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.ELOSZL",
        canonical: "NEGBINOMDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.ELOSZLÁS",
        canonical: "NEGBINOM.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.FORDELING",
        canonical: "NEGBINOM.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.FORDELING",
        canonical: "NEGBINOMDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.FORDELING.N",
        canonical: "NEGBINOM.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.FÖRD",
        canonical: "NEGBINOM.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.VERD",
        canonical: "NEGBINOM.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOM.VERT",
        canonical: "NEGBINOM.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOMFORDELING",
        canonical: "NEGBINOMDIST",
        languages: &["da"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOMFÖRD",
        canonical: "NEGBINOMDIST",
        languages: &["sv"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "NEGBINOMVERT",
        canonical: "NEGBINOMDIST",
        languages: &["de"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "NEGBİNOM.DAĞ",
        canonical: "NEGBINOM.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "NEGBİNOMDAĞ",
        canonical: "NEGBINOMDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "NELIÖJUURI",
        canonical: "SQRT",
        languages: &["fi"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "NELIÖJUURI.PII",
        canonical: "SQRTPI",
        languages: &["fi"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "NELIÖSUMMA",
        canonical: "SUMSQ",
        languages: &["fi"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "NELIÖSUMMIEN.EROTUS",
        canonical: "SUMX2MY2",
        languages: &["fi"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "NELIÖSUMMIEN.SUMMA",
        canonical: "SUMX2PY2",
        languages: &["fi"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "NELJÄNNES",
        canonical: "QUARTILE",
        languages: &["fi"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "NELJÄNNES.SIS",
        canonical: "QUARTILE.INC",
        languages: &["fi"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "NELJÄNNES.ULK",
        canonical: "QUARTILE.EXC",
        languages: &["fi"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NEM",
        canonical: "NOT",
        languages: &["hu"],
    },
    // MS: excel/functions/take-function
    LocalizedFunctionAlias {
        localized: "NEMEN",
        canonical: "TAKE",
        languages: &["nl"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "NEPRAVDA",
        canonical: "FALSE",
        languages: &["cs"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "NEPŘÍMÝ.ODKAZ",
        canonical: "INDIRECT",
        languages: &["cs"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NETNUVÄRDE",
        canonical: "NPV",
        languages: &["sv"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "NETT.ARBEIDSDAGER",
        canonical: "NETWORKDAYS",
        languages: &["nb"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "NETT.ARBEIDSDAGER.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["nb"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "NETTJENESTE",
        canonical: "WEBSERVICE",
        languages: &["nb"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "NETTO.NUTIDSVÆRDI",
        canonical: "XNPV",
        languages: &["da"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "NETTO.WERKDAGEN",
        canonical: "NETWORKDAYS",
        languages: &["nl"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "NETTOARBEITSTAGE",
        canonical: "NETWORKDAYS",
        languages: &["de"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "NETTOARBEITSTAGE.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["de"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "NETTOARBETSDAGAR",
        canonical: "NETWORKDAYS",
        languages: &["sv"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "NETTOARBETSDAGAR.INT",
        canonical: "NETWORKDAYS.INTL",
        languages: &["sv"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NHW",
        canonical: "NPV",
        languages: &["nl"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "NHW2",
        canonical: "XNPV",
        languages: &["nl"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NICHT",
        canonical: "NOT",
        languages: &["de"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NIE",
        canonical: "NOT",
        languages: &["pl"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NIET",
        canonical: "NOT",
        languages: &["nl"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "NJAKSO",
        canonical: "NPER",
        languages: &["fi"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NMÉ",
        canonical: "NPV",
        languages: &["hu"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NNA",
        canonical: "NPV",
        languages: &["fi"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "NNA.JAKSOTON",
        canonical: "XNPV",
        languages: &["fi"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NNV",
        canonical: "NPV",
        languages: &["nb"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NO",
        canonical: "NOT",
        languages: &["es"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "NO.SEMAINE",
        canonical: "WEEKNUM",
        languages: &["fr"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "NO.SEMAINE.ISO",
        canonical: "ISOWEEKNUM",
        languages: &["fr"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "NOD",
        canonical: "NA",
        languages: &["es"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "NOMAVK",
        canonical: "YIELD",
        languages: &["sv"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "NOMAVKDISK",
        canonical: "YIELDDISC",
        languages: &["sv"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "NOMAVKFÖRF",
        canonical: "YIELDMAT",
        languages: &["sv"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NOMINALE",
        canonical: "NOMINAL",
        languages: &["it"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NOMINALE.RENTE",
        canonical: "NOMINAL",
        languages: &["nl"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NOMINALNA",
        canonical: "NOMINAL",
        languages: &["pl"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NOMINEL",
        canonical: "NOMINAL",
        languages: &["da"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NOMINELL",
        canonical: "NOMINAL",
        languages: &["nb"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "NOMPROPIO",
        canonical: "PROPER",
        languages: &["es"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "NOMPROPRE",
        canonical: "PROPER",
        languages: &["fr"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NOMRÄNTA",
        canonical: "NOMINAL",
        languages: &["sv"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NOMİNAL",
        canonical: "NOMINAL",
        languages: &["tr"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NON",
        canonical: "NOT",
        languages: &["fr", "it"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "NON.DISP",
        canonical: "NA",
        languages: &["it"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.DAĞ",
        canonical: "NORM.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORM.ELOSZL",
        canonical: "NORMDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.ELOSZLÁS",
        canonical: "NORM.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.FORDELING",
        canonical: "NORM.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.FÖRD",
        canonical: "NORM.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "NORM.INV.N",
        canonical: "NORM.INV",
        languages: &["nl"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "NORM.INVERZ",
        canonical: "NORM.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.JAKAUMA",
        canonical: "NORM.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORM.JAKAUMA",
        canonical: "NORMDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/norminv-function
    LocalizedFunctionAlias {
        localized: "NORM.JAKAUMA.KÄÄNT",
        canonical: "NORMINV",
        languages: &["fi"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "NORM.JAKAUMA.NORMIT",
        canonical: "NORMSDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "NORM.JAKAUMA.NORMIT.KÄÄNT",
        canonical: "NORMSINV",
        languages: &["fi"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.S.DAĞ",
        canonical: "NORM.S.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.S.ELOSZLÁS",
        canonical: "NORM.S.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.S.FORDELING",
        canonical: "NORM.S.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.S.FÖRD",
        canonical: "NORM.S.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "NORM.S.INVERZ",
        canonical: "NORM.S.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "NORM.S.TERS",
        canonical: "NORM.S.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.S.VERD",
        canonical: "NORM.S.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.S.VERT",
        canonical: "NORM.S.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "NORM.TERS",
        canonical: "NORM.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.VERD",
        canonical: "NORM.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORM.VERD",
        canonical: "NORMDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORM.VERT",
        canonical: "NORM.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "NORMAALI.JAKAUMA.KÄÄNT",
        canonical: "NORM.INV",
        languages: &["fi"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "NORMAL.FORDELING",
        canonical: "NORM.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORMALFORDELING",
        canonical: "NORMDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMALISER",
        canonical: "STANDARDIZE",
        languages: &["nb"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMALISEREN",
        canonical: "STANDARDIZE",
        languages: &["nl"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMALIZACION",
        canonical: "STANDARDIZE",
        languages: &["es"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMALIZAR",
        canonical: "STANDARDIZE",
        languages: &["pt"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMALIZUJ",
        canonical: "STANDARDIZE",
        languages: &["pl"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMALIZZA",
        canonical: "STANDARDIZE",
        languages: &["it"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMALIZÁLÁS",
        canonical: "STANDARDIZE",
        languages: &["hu"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORMDAĞ",
        canonical: "NORMDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORMFORDELING",
        canonical: "NORMDIST",
        languages: &["da"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORMFÖRD",
        canonical: "NORMDIST",
        languages: &["sv"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "NORMITA",
        canonical: "STANDARDIZE",
        languages: &["fi"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "NORMSDAĞ",
        canonical: "NORMSDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "NORMSFORDELING",
        canonical: "NORMSDIST",
        languages: &["nb"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "NORMSFÖRD",
        canonical: "NORMSDIST",
        languages: &["sv"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "NORMSTERS",
        canonical: "NORMSINV",
        languages: &["tr"],
    },
    // MS: excel/functions/norminv-function
    LocalizedFunctionAlias {
        localized: "NORMTERS",
        canonical: "NORMINV",
        languages: &["tr"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "NORMVERT",
        canonical: "NORMDIST",
        languages: &["de"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "NOTIERUNGBRU",
        canonical: "DOLLARFR",
        languages: &["de"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "NOTIERUNGDEZ",
        canonical: "DOLLARDE",
        languages: &["de"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "NOUDA.PIVOT.TIEDOT",
        canonical: "GETPIVOTDATA",
        languages: &["fi"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "NPM",
        canonical: "NPER",
        languages: &["fr"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "NR.BŁĘDU",
        canonical: "ERROR.TYPE",
        languages: &["pl"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "NR.KOLUMNY",
        canonical: "COLUMN",
        languages: &["pl"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "NR.SER.DATY",
        canonical: "EDATE",
        languages: &["pl"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "NR.SER.OST.DN.MIES",
        canonical: "EOMONTH",
        languages: &["pl"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "NROARVO",
        canonical: "NUMBERVALUE",
        languages: &["fi"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "NSAT",
        canonical: "TRUNC",
        languages: &["tr"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "NSHORA",
        canonical: "TIME",
        languages: &["es"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "NU",
        canonical: "NOW",
        languages: &["da", "nl", "sv"],
    },
    // MS: excel/functions/n-function
    LocalizedFunctionAlias {
        localized: "NUM",
        canonical: "N",
        languages: &["it"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "NUM.CED",
        canonical: "COUPNUM",
        languages: &["it"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "NUM.DE.SEMANA",
        canonical: "WEEKNUM",
        languages: &["es"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "NUM.RATE",
        canonical: "NPER",
        languages: &["it"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "NUM.SETTIMANA",
        canonical: "WEEKNUM",
        languages: &["it"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "NUM.SETTIMANA.ISO",
        canonical: "ISOWEEKNUM",
        languages: &["it"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "NUM.TYG",
        canonical: "WEEKNUM",
        languages: &["pl"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "NUMERIEKE.WAARDE",
        canonical: "NUMBERVALUE",
        languages: &["nl"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "NUMERO.ARABE",
        canonical: "ARABIC",
        languages: &["es"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "NUMERO.ROMANO",
        canonical: "ROMAN",
        languages: &["es"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "NUMERO.VALORE",
        canonical: "NUMBERVALUE",
        languages: &["it"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "NUMSEMANAISO",
        canonical: "ISOWEEKNUM",
        languages: &["pt"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "NUTIDSVÆRDI",
        canonical: "NPV",
        languages: &["da"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "NUVÄRDE",
        canonical: "PV",
        languages: &["sv"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "NV",
        canonical: "NA",
        languages: &["de"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "NV",
        canonical: "PV",
        languages: &["da"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "NYNÍ",
        canonical: "NOW",
        languages: &["cs"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "NYT",
        canonical: "NOW",
        languages: &["fi"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "NÁHČÍSLO",
        canonical: "RAND",
        languages: &["cs"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "NÃO",
        canonical: "NOT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "NÃO.DISP",
        canonical: "NA",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "NÅ",
        canonical: "NOW",
        languages: &["nb"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "NÅVERDI",
        canonical: "PV",
        languages: &["nb"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "NÉGYZETÖSSZEG",
        canonical: "SUMSQ",
        languages: &["hu"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "NÉVLEGES",
        canonical: "NOMINAL",
        languages: &["hu"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "NÖV",
        canonical: "GROWTH",
        languages: &["hu"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "NÚM.CARACT",
        canonical: "LEN",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "NÚM.CARACTB",
        canonical: "LENB",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "NÚM.CARAT",
        canonical: "LEN",
        languages: &["pt"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "NÚM.CARATB",
        canonical: "LENB",
        languages: &["pt"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "NÚMSEMANA",
        canonical: "WEEKNUM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "NÚMSEMANAISO",
        canonical: "ISOWEEKNUM",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "O",
        canonical: "OR",
        languages: &["es", "it"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "O.CZAS.TRWANIA",
        canonical: "PDURATION",
        languages: &["pl"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "O.PROSTŘEDÍ",
        canonical: "INFO",
        languages: &["cs"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "OBEB",
        canonical: "GCD",
        languages: &["tr"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "OBERGRENZE",
        canonical: "CEILING",
        languages: &["de"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "OBERGRENZE.GENAU",
        canonical: "CEILING.PRECISE",
        languages: &["de"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "OBERGRENZE.MATHEMATIK",
        canonical: "CEILING.MATH",
        languages: &["de"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "OBLIG.ANTALL",
        canonical: "COUPNUM",
        languages: &["nb"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "OBLIG.DAG.FORRIGE",
        canonical: "COUPPCD",
        languages: &["nb"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "OBLIG.DAGER",
        canonical: "COUPDAYS",
        languages: &["nb"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "OBLIG.DAGER.EF",
        canonical: "COUPNCD",
        languages: &["nb"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "OBLIG.DAGER.FF",
        canonical: "COUPDAYBS",
        languages: &["nb"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "OBLIG.DAGER.NF",
        canonical: "COUPDAYSNC",
        languages: &["nb"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "OBLIG.HINTA",
        canonical: "TBILLPRICE",
        languages: &["fi"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "OBLIG.TUOTTO",
        canonical: "TBILLYIELD",
        languages: &["fi"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "OBLIG.TUOTTOPROS",
        canonical: "TBILLEQ",
        languages: &["fi"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "OBSZARY",
        canonical: "AREAS",
        languages: &["pl"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "OBTERDADOSDIN",
        canonical: "GETPIVOTDATA",
        languages: &["pt"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OCT.A.BIN",
        canonical: "OCT2BIN",
        languages: &["es"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OCT.A.DEC",
        canonical: "OCT2DEC",
        languages: &["es"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OCT.A.HEX",
        canonical: "OCT2HEX",
        languages: &["es"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OCT.BINARIO",
        canonical: "OCT2BIN",
        languages: &["it"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OCT.DECIMALE",
        canonical: "OCT2DEC",
        languages: &["it"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OCT.HEX",
        canonical: "OCT2HEX",
        languages: &["it"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OCT.N.BIN",
        canonical: "OCT2BIN",
        languages: &["nl"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OCT.N.DEC",
        canonical: "OCT2DEC",
        languages: &["nl"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OCT.N.HEX",
        canonical: "OCT2HEX",
        languages: &["nl"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OCTABIN",
        canonical: "OCT2BIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OCTADEC",
        canonical: "OCT2DEC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OCTAHEX",
        canonical: "OCT2HEX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OCTBIN",
        canonical: "OCT2BIN",
        languages: &["fr"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OCTDEC",
        canonical: "OCT2DEC",
        languages: &["fr"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OCTHEX",
        canonical: "OCT2HEX",
        languages: &["fr"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "OCZYŚĆ",
        canonical: "CLEAN",
        languages: &["pl"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "ODCH.KWADRATOWE",
        canonical: "DEVSQ",
        languages: &["pl"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "ODCH.STAND.POPUL",
        canonical: "STDEV.P",
        languages: &["pl"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "ODCH.STANDARD.POPUL",
        canonical: "STDEVP",
        languages: &["pl"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "ODCH.STANDARD.POPUL.A",
        canonical: "STDEVPA",
        languages: &["pl"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "ODCH.STANDARD.PRÓBKI",
        canonical: "STDEV.S",
        languages: &["pl"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "ODCH.STANDARDOWE",
        canonical: "STDEV",
        languages: &["pl"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "ODCH.STANDARDOWE.A",
        canonical: "STDEVA",
        languages: &["pl"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "ODCH.ŚREDNIE",
        canonical: "AVEDEV",
        languages: &["pl"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "ODCIĘTA",
        canonical: "INTERCEPT",
        languages: &["pl"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "ODER",
        canonical: "OR",
        languages: &["de"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "ODKAZ",
        canonical: "ADDRESS",
        languages: &["cs"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "ODMOCNINA",
        canonical: "SQRT",
        languages: &["cs"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "ODPIS.LIN",
        canonical: "SLN",
        languages: &["cs"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "ODPIS.NELIN",
        canonical: "SYD",
        languages: &["cs"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "ODPIS.ZA.INT",
        canonical: "VDB",
        languages: &["cs"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "ODPIS.ZRYCH",
        canonical: "DB",
        languages: &["cs"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "ODPIS.ZRYCH2",
        canonical: "DDB",
        languages: &["cs"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "OF",
        canonical: "OR",
        languages: &["nl"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "OG",
        canonical: "AND",
        languages: &["da"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "OGGI",
        canonical: "TODAY",
        languages: &["it"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "OIKAISTU.NELIÖSUMMA",
        canonical: "DEVSQ",
        languages: &["fi"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "OIKEA",
        canonical: "RIGHT",
        languages: &["fi"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "OIKEAB",
        canonical: "RIGHTB",
        languages: &["fi"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "OKEK",
        canonical: "LCM",
        languages: &["tr"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OKT.BIN",
        canonical: "OCT2BIN",
        languages: &["hu"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OKT.DEC",
        canonical: "OCT2DEC",
        languages: &["hu"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OKT.HEX",
        canonical: "OCT2HEX",
        languages: &["hu"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OKT.TIL.BIN",
        canonical: "OCT2BIN",
        languages: &["da"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OKT.TIL.DEC",
        canonical: "OCT2DEC",
        languages: &["da"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OKT.TIL.HEX",
        canonical: "OCT2HEX",
        languages: &["da"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OKT.TILL.BIN",
        canonical: "OCT2BIN",
        languages: &["sv"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OKT.TILL.DEC",
        canonical: "OCT2DEC",
        languages: &["sv"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OKT.TILL.HEX",
        canonical: "OCT2HEX",
        languages: &["sv"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OKTBIN",
        canonical: "OCT2BIN",
        languages: &["fi"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OKTDES",
        canonical: "OCT2DEC",
        languages: &["fi"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OKTHEKSA",
        canonical: "OCT2HEX",
        languages: &["fi"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OKTINBIN",
        canonical: "OCT2BIN",
        languages: &["de"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OKTINDEZ",
        canonical: "OCT2DEC",
        languages: &["de"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OKTINHEX",
        canonical: "OCT2HEX",
        languages: &["de"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "OKTTILBIN",
        canonical: "OCT2BIN",
        languages: &["nb"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "OKTTILDES",
        canonical: "OCT2DEC",
        languages: &["nb"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "OKTTILHEKS",
        canonical: "OCT2HEX",
        languages: &["nb"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "OLASILIK",
        canonical: "PROB",
        languages: &["tr"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "OM",
        canonical: "IF",
        languages: &["sv"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "OMFEL",
        canonical: "IFERROR",
        languages: &["sv"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "OMRÅDEN",
        canonical: "AREAS",
        languages: &["sv"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "OMRÅDER",
        canonical: "AREAS",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "OMSAKNAS",
        canonical: "IFNA",
        languages: &["sv"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "ONDALIK",
        canonical: "DECIMAL",
        languages: &["tr"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "ONEVEN",
        canonical: "ODD",
        languages: &["nl"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ONKAAVA",
        canonical: "ISFORMULA",
        languages: &["fi"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ONPARILLINEN",
        canonical: "ISEVEN",
        languages: &["fi"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ONPARITON",
        canonical: "ISODD",
        languages: &["fi"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "ONWAAR",
        canonical: "FALSE",
        languages: &["nl"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "OPAKOVAT",
        canonical: "REPT",
        languages: &["cs"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "OPBRENGST",
        canonical: "RECEIVED",
        languages: &["nl"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "OPPHØYD.I",
        canonical: "POWER",
        languages: &["nb"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "ORA",
        canonical: "HOUR",
        languages: &["it"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "ORARIO",
        canonical: "TIME",
        languages: &["it"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "ORARIO.VALORE",
        canonical: "TIMEVALUE",
        languages: &["it"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "ORAZ",
        canonical: "AND",
        languages: &["pl"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "ORDEM",
        canonical: "RANK",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "ORDEM.EQ",
        canonical: "RANK.EQ",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "ORDEM.MÉD",
        canonical: "RANK.AVG",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "ORDEM.PERCENTUAL",
        canonical: "PERCENTRANK",
        languages: &["pt"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "ORDEM.PERCENTUAL.EXC",
        canonical: "PERCENTRANK.EXC",
        languages: &["pt"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "ORDEM.PERCENTUAL.INC",
        canonical: "PERCENTRANK.INC",
        languages: &["pt"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "ORDEM.PORCENTUAL",
        canonical: "PERCENTRANK",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "ORDEM.PORCENTUAL.EXC",
        canonical: "PERCENTRANK.EXC",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "ORDEM.PORCENTUAL.INC",
        canonical: "PERCENTRANK.INC",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "ORDONNEE.ORIGINE",
        canonical: "INTERCEPT",
        languages: &["fr"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "ORTAB",
        canonical: "MIDB",
        languages: &["tr"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "ORTALAMA",
        canonical: "AVERAGE",
        languages: &["tr"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "ORTALAMAA",
        canonical: "AVERAGEA",
        languages: &["tr"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "ORTANCA",
        canonical: "MEDIAN",
        languages: &["tr"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "ORTSAP",
        canonical: "AVEDEV",
        languages: &["tr"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "OSAMÄÄRÄ",
        canonical: "QUOTIENT",
        languages: &["fi"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "OSOITE",
        canonical: "ADDRESS",
        languages: &["fi"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "OSZLOP",
        canonical: "COLUMN",
        languages: &["hu"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "OSZLOPOK",
        canonical: "COLUMNS",
        languages: &["hu"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "OTN",
        canonical: "TBILLEQ",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "OTNLUCRO",
        canonical: "TBILLYIELD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "OTNVALOR",
        canonical: "TBILLPRICE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "OU",
        canonical: "OR",
        languages: &["fr", "pt", "pt-BR"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "OUX",
        canonical: "XOR",
        languages: &["fr"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "P.DURACION",
        canonical: "PDURATION",
        languages: &["es"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "P.RATA",
        canonical: "PPMT",
        languages: &["it"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "PADLÓ",
        canonical: "FLOOR",
        languages: &["hu"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "PADLÓ.MAT",
        canonical: "FLOOR.MATH",
        languages: &["hu"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "PADLÓ.PONTOS",
        canonical: "FLOOR.PRECISE",
        languages: &["hu"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "PADRONIZAR",
        canonical: "STANDARDIZE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "PAGO",
        canonical: "PMT",
        languages: &["es"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "PAGO.INT.ENTRE",
        canonical: "CUMIPMT",
        languages: &["es"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "PAGO.PRINC.ENTRE",
        canonical: "CUMPRINC",
        languages: &["es"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "PAGOINT",
        canonical: "IPMT",
        languages: &["es"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "PAGOPRIN",
        canonical: "PPMT",
        languages: &["es"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "PAIR",
        canonical: "EVEN",
        languages: &["fr"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "PAR",
        canonical: "EVEN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "PARI",
        canonical: "EVEN",
        languages: &["it"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "PARILLINEN",
        canonical: "EVEN",
        languages: &["fi"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "PARITON",
        canonical: "ODD",
        languages: &["fi"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "PARITON.ENS.NIMELLISARVO",
        canonical: "ODDFPRICE",
        languages: &["fi"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "PARITON.ENS.TUOTTO",
        canonical: "ODDFYIELD",
        languages: &["fi"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "PARITON.VIIM.NIMELLISARVO",
        canonical: "ODDLPRICE",
        languages: &["fi"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "PARITON.VIIM.TUOTTO",
        canonical: "ODDLYIELD",
        languages: &["fi"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "PARÂMETRO",
        canonical: "SWITCH",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "PARÇAAL",
        canonical: "MID",
        languages: &["tr"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "PASSA",
        canonical: "MATCH",
        languages: &["sv"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "PBET",
        canonical: "PPMT",
        languages: &["nl"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "PDURAÇÃO",
        canonical: "PDURATION",
        languages: &["pt"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "PDUREE",
        canonical: "PDURATION",
        languages: &["fr"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "PDUUR",
        canonical: "PDURATION",
        languages: &["nl"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "PEARSON.NELIÖ",
        canonical: "RSQ",
        languages: &["fi"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "PENDENZA",
        canonical: "SLOPE",
        languages: &["it"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "PENDIENTE",
        canonical: "SLOPE",
        languages: &["es"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "PENTE",
        canonical: "SLOPE",
        languages: &["fr"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "PER.SZÁM",
        canonical: "NPER",
        languages: &["hu"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "PERCEK",
        canonical: "MINUTE",
        languages: &["hu"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "PERCENT.RANG",
        canonical: "PERCENTRANK",
        languages: &["nl"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "PERCENT.RANGO",
        canonical: "PERCENTRANK",
        languages: &["it"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "PERCENTIEL",
        canonical: "PERCENTILE",
        languages: &["nl"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "PERCENTIEL.EXC",
        canonical: "PERCENTILE.EXC",
        languages: &["nl"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "PERCENTIEL.INC",
        canonical: "PERCENTILE.INC",
        languages: &["nl"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "PERCENTIL",
        canonical: "PERCENTILE",
        languages: &["cs", "es", "pt", "pt-BR", "sv"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "PERCENTIL.EXC",
        canonical: "PERCENTILE.EXC",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "PERCENTIL.EXK",
        canonical: "PERCENTILE.EXC",
        languages: &["sv"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "PERCENTIL.INC",
        canonical: "PERCENTILE.INC",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "PERCENTIL.INK",
        canonical: "PERCENTILE.INC",
        languages: &["sv"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "PERCENTILIS",
        canonical: "PERCENTILE",
        languages: &["hu"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "PERCENTILIS.KIZÁR",
        canonical: "PERCENTILE.EXC",
        languages: &["hu"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "PERCENTILIS.TARTALMAZ",
        canonical: "PERCENTILE.INC",
        languages: &["hu"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "PERCENTYL",
        canonical: "PERCENTILE",
        languages: &["pl"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "PERCENTYL.PRZEDZ.OTW",
        canonical: "PERCENTILE.EXC",
        languages: &["pl"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "PERCENTYL.PRZEDZ.ZAMK",
        canonical: "PERCENTILE.INC",
        languages: &["pl"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "PERIODER",
        canonical: "NPER",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTAATIO",
        canonical: "PERMUT",
        languages: &["fi"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTAATIOA",
        canonical: "PERMUTATIONA",
        languages: &["fi"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTACE",
        canonical: "PERMUT",
        languages: &["cs"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTACIONES",
        canonical: "PERMUT",
        languages: &["es"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTACIONES.A",
        canonical: "PERMUTATIONA",
        languages: &["es"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTACJE",
        canonical: "PERMUT",
        languages: &["pl"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTACJE.A",
        canonical: "PERMUTATIONA",
        languages: &["pl"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTAR",
        canonical: "PERMUT",
        languages: &["pt"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTAR.R",
        canonical: "PERMUTATIONA",
        languages: &["pt"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTAS",
        canonical: "PERMUTATIONA",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTASJONA",
        canonical: "PERMUTATIONA",
        languages: &["nb"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTATIE.A",
        canonical: "PERMUTATIONA",
        languages: &["nl"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTATIES",
        canonical: "PERMUT",
        languages: &["nl"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTATION",
        canonical: "PERMUT",
        languages: &["fr"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTAZIONE",
        canonical: "PERMUT",
        languages: &["it"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMUTAZIONE.VALORI",
        canonical: "PERMUTATIONA",
        languages: &["it"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMUTER",
        canonical: "PERMUT",
        languages: &["nb"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "PERMÜTASYON",
        canonical: "PERMUT",
        languages: &["tr"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "PERMÜTASYONA",
        canonical: "PERMUTATIONA",
        languages: &["tr"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "PERSENTIL",
        canonical: "PERCENTILE",
        languages: &["nb"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "PERSENTIL.EKS",
        canonical: "PERCENTILE.EXC",
        languages: &["nb"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "PERSENTIL.INK",
        canonical: "PERCENTILE.INC",
        languages: &["nb"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "PERUS",
        canonical: "BASE",
        languages: &["fi"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "PETITE.VALEUR",
        canonical: "SMALL",
        languages: &["fr"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "PGCD",
        canonical: "GCD",
        languages: &["fr"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "PGTO",
        canonical: "PMT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "PGTOCAPACUM",
        canonical: "CUMPRINC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "PGTOJURACUM",
        canonical: "CUMIPMT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "PHAKU",
        canonical: "VLOOKUP",
        languages: &["fi"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "PHONETIQUE",
        canonical: "PHONETIC",
        languages: &["fr"],
    },
    // MS: excel/functions/pi-function
    LocalizedFunctionAlias {
        localized: "PI.GRECO",
        canonical: "PI",
        languages: &["it"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "PICCOLO",
        canonical: "SMALL",
        languages: &["it"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "PIENET",
        canonical: "LOWER",
        languages: &["fi"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "PIENI",
        canonical: "SMALL",
        languages: &["fi"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "PIENIN.YHT.JAETTAVA",
        canonical: "LCM",
        languages: &["fi"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "PIERW.PI",
        canonical: "SQRTPI",
        languages: &["pl"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "PIERWIASTEK",
        canonical: "SQRT",
        languages: &["pl"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "PIERWIASTEK.LICZBY.ZESP",
        canonical: "IMSQRT",
        languages: &["pl"],
    },
    // MS: excel/functions/pi-function
    LocalizedFunctionAlias {
        localized: "PII",
        canonical: "PI",
        languages: &["fi"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "PITUUS",
        canonical: "LEN",
        languages: &["fi"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "PITUUSB",
        canonical: "LENB",
        languages: &["fi"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "PIVOTDATENZUORDNEN",
        canonical: "GETPIVOTDATA",
        languages: &["de"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "PIÙ.SE",
        canonical: "IFS",
        languages: &["it"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "PLADS",
        canonical: "RANK",
        languages: &["da"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "PLADS.GNSN",
        canonical: "RANK.AVG",
        languages: &["da"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "PLADS.LIGE",
        canonical: "RANK.EQ",
        languages: &["da"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "PLAFON",
        canonical: "CEILING",
        languages: &["hu"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "PLAFON.MAT",
        canonical: "CEILING.MATH",
        languages: &["hu"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "PLAFON.PONTOS",
        canonical: "CEILING.PRECISE",
        languages: &["hu"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "PLAFOND",
        canonical: "CEILING",
        languages: &["fr"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "PLAFOND.MATH",
        canonical: "CEILING.MATH",
        languages: &["fr"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "PLAFOND.PRECIS",
        canonical: "CEILING.PRECISE",
        languages: &["fr"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "PLAN",
        canonical: "SHEET",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "PLANCHER",
        canonical: "FLOOR",
        languages: &["fr"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "PLANCHER.MATH",
        canonical: "FLOOR.MATH",
        languages: &["fr"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "PLANCHER.PRECIS",
        canonical: "FLOOR.PRECISE",
        languages: &["fr"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "PLANS",
        canonical: "SHEETS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "PLATBA",
        canonical: "PMT",
        languages: &["cs"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "PLATBA.ZÁKLAD",
        canonical: "PPMT",
        languages: &["cs"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "PLATBA.ÚROK",
        canonical: "IPMT",
        languages: &["cs"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "PLÖPTID",
        canonical: "PDURATION",
        languages: &["sv"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "PODAJ.POZYCJĘ",
        canonical: "MATCH",
        languages: &["pl"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "PODSTAW",
        canonical: "SUBSTITUTE",
        languages: &["pl"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "PODSTAWA",
        canonical: "BASE",
        languages: &["pl"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "POIMI.TEKSTI",
        canonical: "MID",
        languages: &["fi"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "POIMI.TEKSTIB",
        canonical: "MIDB",
        languages: &["fi"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "POISSON.DAĞ",
        canonical: "POISSON.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "POISSON.ELOSZLÁS",
        canonical: "POISSON.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "POISSON.FORDELING",
        canonical: "POISSON.DIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "POISSON.FÖRD",
        canonical: "POISSON.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "POISSON.JAKAUMA",
        canonical: "POISSON.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "POISSON.VERD",
        canonical: "POISSON.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "POISSON.VERT",
        canonical: "POISSON.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "POISTA.VÄLIT",
        canonical: "TRIM",
        languages: &["fi"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "POLINOMIAL",
        canonical: "MULTINOMIAL",
        languages: &["pt"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "POLYNOMIAL",
        canonical: "MULTINOMIAL",
        languages: &["de"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "POLÍČKO",
        canonical: "CELL",
        languages: &["cs"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "PORÓWNAJ",
        canonical: "EXACT",
        languages: &["pl"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "POS.NEG",
        canonical: "SIGN",
        languages: &["nl"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "POSUN",
        canonical: "OFFSET",
        languages: &["cs"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "POTENCIA",
        canonical: "POWER",
        languages: &["es"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "POTENSSI",
        canonical: "POWER",
        languages: &["fi"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "POTENZ",
        canonical: "POWER",
        languages: &["de"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "POTENZA",
        canonical: "POWER",
        languages: &["it"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "POTENZREIHE",
        canonical: "SERIESSUM",
        languages: &["de"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "POTÊNCIA",
        canonical: "POWER",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "POTĘGA",
        canonical: "POWER",
        languages: &["pl"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "POTĘGA.LICZBY.ZESP",
        canonical: "IMPOWER",
        languages: &["pl"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "POWT",
        canonical: "REPT",
        languages: &["pl"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "POZVYHLEDAT",
        canonical: "MATCH",
        languages: &["cs"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "POZYCJA",
        canonical: "RANK",
        languages: &["pl"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "POZYCJA.NAJW",
        canonical: "RANK.EQ",
        languages: &["pl"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "POZYCJA.ŚR",
        canonical: "RANK.AVG",
        languages: &["pl"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "POČET",
        canonical: "COUNT",
        languages: &["cs"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "POČET.BLOKŮ",
        canonical: "AREAS",
        languages: &["cs"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "POČET.OBDOBÍ",
        canonical: "NPER",
        languages: &["cs"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "POČET2",
        canonical: "COUNTA",
        languages: &["cs"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "POŁĄCZ.TEKSTY",
        canonical: "TEXTJOIN",
        languages: &["pl"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "PPCM",
        canonical: "LCM",
        languages: &["fr"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "PPGTO",
        canonical: "PPMT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "PRAVDA",
        canonical: "TRUE",
        languages: &["cs"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "PRAWDA",
        canonical: "TRUE",
        languages: &["pl"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "PRAWDPD",
        canonical: "PROB",
        languages: &["pl"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "PRAWY",
        canonical: "RIGHT",
        languages: &["pl"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "PRAWY.B",
        canonical: "RIGHTB",
        languages: &["pl"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "PRECIO",
        canonical: "PRICE",
        languages: &["es"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "PRECIO.DESCUENTO",
        canonical: "PRICEDISC",
        languages: &["es"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "PRECIO.PER.IRREGULAR.1",
        canonical: "ODDFPRICE",
        languages: &["es"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "PRECIO.PER.IRREGULAR.2",
        canonical: "ODDLPRICE",
        languages: &["es"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "PRECIO.VENCIMIENTO",
        canonical: "PRICEMAT",
        languages: &["es"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "PREZZO",
        canonical: "PRICE",
        languages: &["it"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "PREZZO.PRIMO.IRR",
        canonical: "ODDFPRICE",
        languages: &["it"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "PREZZO.SCAD",
        canonical: "PRICEMAT",
        languages: &["it"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "PREZZO.SCONT",
        canonical: "PRICEDISC",
        languages: &["it"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "PREZZO.ULTIMO.IRR",
        canonical: "ODDLPRICE",
        languages: &["it"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "PREÇO",
        canonical: "PRICE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "PREÇODESC",
        canonical: "PRICEDISC",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "PREÇOPRIMINC",
        canonical: "ODDFPRICE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "PREÇOVENC",
        canonical: "PRICEMAT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "PREÇOÚLTINC",
        canonical: "ODDLPRICE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "PRI.MAIÚSCULA",
        canonical: "PROPER",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "PRIJS.DISCONTO",
        canonical: "PRICEDISC",
        languages: &["nl"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "PRIJS.NOM",
        canonical: "PRICE",
        languages: &["nl"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "PRIJS.VERVALDAG",
        canonical: "PRICEMAT",
        languages: &["nl"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "PRINCPER",
        canonical: "PPMT",
        languages: &["fr"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "PRIS",
        canonical: "PRICE",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "PRIS.DISKONTERT",
        canonical: "PRICEDISC",
        languages: &["nb"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "PRIS.FORFALL",
        canonical: "PRICEMAT",
        languages: &["nb"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "PRISDISK",
        canonical: "PRICEDISC",
        languages: &["sv"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "PRISFÖRF",
        canonical: "PRICEMAT",
        languages: &["sv"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "PRIX.BON.TRESOR",
        canonical: "TBILLPRICE",
        languages: &["fr"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "PRIX.DCOUPON.IRREG",
        canonical: "ODDLPRICE",
        languages: &["fr"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "PRIX.DEC",
        canonical: "DOLLARDE",
        languages: &["fr"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "PRIX.FRAC",
        canonical: "DOLLARFR",
        languages: &["fr"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "PRIX.PCOUPON.IRREG",
        canonical: "ODDFPRICE",
        languages: &["fr"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "PRIX.TITRE",
        canonical: "PRICE",
        languages: &["fr"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "PRIX.TITRE.ECHEANCE",
        canonical: "PRICEMAT",
        languages: &["fr"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "PROBABILIDAD",
        canonical: "PROB",
        languages: &["es"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "PROBABILITE",
        canonical: "PROB",
        languages: &["fr"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "PROBABILITÀ",
        canonical: "PROB",
        languages: &["it"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "PROC",
        canonical: "LOOKUP",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "PROC.POZ.PRZEDZ.OTW",
        canonical: "PERCENTRANK.EXC",
        languages: &["pl"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "PROC.POZ.PRZEDZ.ZAMK",
        canonical: "PERCENTRANK.INC",
        languages: &["pl"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "PROCENT.POZYCJA",
        canonical: "PERCENTRANK",
        languages: &["pl"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "PROCENTPLADS",
        canonical: "PERCENTRANK",
        languages: &["da"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "PROCENTPLADS.MEDTAG",
        canonical: "PERCENTRANK.INC",
        languages: &["da"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "PROCENTPLADS.UDELAD",
        canonical: "PERCENTRANK.EXC",
        languages: &["da"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "PROCENTRANG",
        canonical: "PERCENTRANK",
        languages: &["sv"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "PROCENTRANG.EXC",
        canonical: "PERCENTRANK.EXC",
        languages: &["nl"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "PROCENTRANG.EXK",
        canonical: "PERCENTRANK.EXC",
        languages: &["sv"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "PROCENTRANG.INC",
        canonical: "PERCENTRANK.INC",
        languages: &["nl"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "PROCENTRANG.INK",
        canonical: "PERCENTRANK.INC",
        languages: &["sv"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "PROCH",
        canonical: "HLOOKUP",
        languages: &["pt", "pt-BR"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "PROCURAR",
        canonical: "FIND",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "PROCURAR",
        canonical: "SEARCH",
        languages: &["pt"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "PROCURARB",
        canonical: "FINDB",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "PROCURARB",
        canonical: "SEARCHB",
        languages: &["pt"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "PROCV",
        canonical: "VLOOKUP",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "PRODOTTO",
        canonical: "PRODUCT",
        languages: &["it"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "PRODUCTMAT",
        canonical: "MMULT",
        languages: &["nl"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "PRODUCTO",
        canonical: "PRODUCT",
        languages: &["es"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "PRODUIT",
        canonical: "PRODUCT",
        languages: &["fr"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "PRODUITMAT",
        canonical: "MMULT",
        languages: &["fr"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "PRODUKT",
        canonical: "PRODUCT",
        languages: &["da", "de", "nb"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "PRODUKTSUMMA",
        canonical: "SUMPRODUCT",
        languages: &["sv"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "PRODUTO",
        canonical: "PRODUCT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "PROJ.LIN",
        canonical: "LINEST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "PROJ.LOG",
        canonical: "LOGEST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "PROMEDIO",
        canonical: "AVERAGE",
        languages: &["es"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "PROMEDIO.SI",
        canonical: "AVERAGEIF",
        languages: &["es"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "PROMEDIO.SI.CONJUNTO",
        canonical: "AVERAGEIFS",
        languages: &["es"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "PROMEDIOA",
        canonical: "AVERAGEA",
        languages: &["es"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "PROPIEDADMIEMBROCUBO",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["es"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "PROPRIEDADEMEMBROCUBO",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "PROPRIETEMEMBRECUBE",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["fr"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "PROPRIETÀ.MEMBRO.CUBO",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["it"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "PROSENTDEL",
        canonical: "PERCENTRANK",
        languages: &["nb"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "PROSENTDEL.EKS",
        canonical: "PERCENTRANK.EXC",
        languages: &["nb"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "PROSENTDEL.INK",
        canonical: "PERCENTRANK.INC",
        languages: &["nb"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "PROSENTTIJÄRJESTYS",
        canonical: "PERCENTRANK",
        languages: &["fi"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "PROSENTTIJÄRJESTYS.SIS",
        canonical: "PERCENTRANK.INC",
        languages: &["fi"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "PROSENTTIJÄRJESTYS.ULK",
        canonical: "PERCENTRANK.EXC",
        languages: &["fi"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "PROSENTTIPISTE",
        canonical: "PERCENTILE",
        languages: &["fi"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "PROSENTTIPISTE.SIS",
        canonical: "PERCENTILE.INC",
        languages: &["fi"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "PROSENTTIPISTE.ULK",
        canonical: "PERCENTILE.EXC",
        languages: &["fi"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "PROČISTIT",
        canonical: "TRIM",
        languages: &["cs"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.CHI",
        canonical: "CHITEST",
        languages: &["es"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.CHI.INV",
        canonical: "CHIINV",
        languages: &["es"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.CHICUAD",
        canonical: "CHISQ.TEST",
        languages: &["es"],
    },
    // MS: excel/functions/ftest-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.F",
        canonical: "FTEST",
        languages: &["es"],
    },
    // MS: excel/functions/f-test-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.F.N",
        canonical: "F.TEST",
        languages: &["es"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.FISHER.INV",
        canonical: "FISHERINV",
        languages: &["es"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.T",
        canonical: "TTEST",
        languages: &["es"],
    },
    // MS: excel/functions/z-test-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.Z",
        canonical: "Z.TEST",
        languages: &["es"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "PRUEBA.Z",
        canonical: "ZTEST",
        languages: &["es"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "PRZESUNIĘCIE",
        canonical: "OFFSET",
        languages: &["pl"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "PRZEŁĄCZ",
        canonical: "SWITCH",
        languages: &["pl"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "PRÉSZLET",
        canonical: "PPMT",
        languages: &["hu"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "PRÓG.ROZKŁAD.DWUM",
        canonical: "CRITBINOM",
        languages: &["pl"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "PRŮMODCHYLKA",
        canonical: "AVEDEV",
        languages: &["cs"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "PRŮMĚR",
        canonical: "AVERAGE",
        languages: &["cs"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "PSÜRE",
        canonical: "PDURATION",
        languages: &["tr"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "PUISSANCE",
        canonical: "POWER",
        languages: &["fr"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "PUUTTUU",
        canonical: "NA",
        languages: &["fi"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "PVARIGHED",
        canonical: "PDURATION",
        languages: &["da"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "PVARIGHET",
        canonical: "PDURATION",
        languages: &["nb"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "PVMERO",
        canonical: "DATEDIF",
        languages: &["fi"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ",
        canonical: "ROUND",
        languages: &["fi"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.DES.ALAS",
        canonical: "ROUNDDOWN",
        languages: &["fi"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.DES.YLÖS",
        canonical: "ROUNDUP",
        languages: &["fi"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.KERR",
        canonical: "MROUND",
        languages: &["fi"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.KERR.ALAS",
        canonical: "FLOOR",
        languages: &["fi"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.KERR.ALAS.MATEMAATTINEN",
        canonical: "FLOOR.MATH",
        languages: &["fi"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.KERR.ALAS.TARKKA",
        canonical: "FLOOR.PRECISE",
        languages: &["fi"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.KERR.YLÖS",
        canonical: "CEILING",
        languages: &["fi"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.KERR.YLÖS.MATEMAATTINEN",
        canonical: "CEILING.MATH",
        languages: &["fi"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "PYÖRISTÄ.KERR.YLÖS.TARKKA",
        canonical: "CEILING.PRECISE",
        languages: &["fi"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "PÁRATLAN",
        canonical: "ODD",
        languages: &["hu"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "PÁRATLANE",
        canonical: "ISODD",
        languages: &["hu"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "PÁROS",
        canonical: "EVEN",
        languages: &["hu"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "PÁROSE",
        canonical: "ISEVEN",
        languages: &["hu"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "PÄIVÄ",
        canonical: "DAY",
        languages: &["fi"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "PÄIVÄ.KUUKAUSI",
        canonical: "EDATE",
        languages: &["fi"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "PÄIVÄT",
        canonical: "DAYS",
        languages: &["fi"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "PÄIVÄT360",
        canonical: "DAYS360",
        languages: &["fi"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "PÄIVÄYS",
        canonical: "DATE",
        languages: &["fi"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "PÄIVÄYSARVO",
        canonical: "DATEVALUE",
        languages: &["fi"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "PÅLØBRENTE",
        canonical: "ACCRINT",
        languages: &["da"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "PÅLØBRENTE.UDLØB",
        canonical: "ACCRINTM",
        languages: &["da"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "PÅLØPT.FORFALLSRENTE",
        canonical: "ACCRINTM",
        languages: &["nb"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "PÅLØPT.PERIODISK.RENTE",
        canonical: "ACCRINT",
        languages: &["nb"],
    },
    // MS: excel/functions/pi-function
    LocalizedFunctionAlias {
        localized: "Pİ",
        canonical: "PI",
        languages: &["tr"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "QIKV",
        canonical: "MIRR",
        languages: &["de"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "QUADRATESUMME",
        canonical: "SUMSQ",
        languages: &["de"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "QUANTIL",
        canonical: "PERCENTILE",
        languages: &["de"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "QUANTIL.EXKL",
        canonical: "PERCENTILE.EXC",
        languages: &["de"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "QUANTIL.INKL",
        canonical: "PERCENTILE.INC",
        languages: &["de"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "QUANTILSRANG",
        canonical: "PERCENTRANK",
        languages: &["de"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "QUANTILSRANG.EXKL",
        canonical: "PERCENTRANK.EXC",
        languages: &["de"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "QUANTILSRANG.INKL",
        canonical: "PERCENTRANK.INC",
        languages: &["de"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "QUARTIL",
        canonical: "QUARTILE",
        languages: &["cs", "pt", "pt-BR"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "QUARTIL.EXC",
        canonical: "QUARTILE.EXC",
        languages: &["cs", "pt", "pt-BR"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "QUARTIL.INC",
        canonical: "QUARTILE.INC",
        languages: &["cs", "pt", "pt-BR"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "QUARTILE.EXCLURE",
        canonical: "QUARTILE.EXC",
        languages: &["fr"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "QUARTILE.EXKL",
        canonical: "QUARTILE.EXC",
        languages: &["de"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "QUARTILE.INCLURE",
        canonical: "QUARTILE.INC",
        languages: &["fr"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "QUARTILE.INKL",
        canonical: "QUARTILE.INC",
        languages: &["de"],
    },
    // MS: excel/functions/wrapcols-function
    LocalizedFunctionAlias {
        localized: "QUEBRARCOLS",
        canonical: "WRAPCOLS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "QUOCIENTE",
        canonical: "QUOTIENT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "QUOZIENTE",
        canonical: "QUOTIENT",
        languages: &["it"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "R.KWADRAAT",
        canonical: "RSQ",
        languages: &["nl"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "R.KWADRAT",
        canonical: "RSQ",
        languages: &["pl"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "R.YDELSE",
        canonical: "IPMT",
        languages: &["da"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "RACINE",
        canonical: "SQRT",
        languages: &["fr"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "RACINE.PI",
        canonical: "SQRTPI",
        languages: &["fr"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "RAD",
        canonical: "ROW",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "RADER",
        canonical: "ROWS",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIAANIT",
        canonical: "RADIANS",
        languages: &["fi"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIALEN",
        canonical: "RADIANS",
        languages: &["nl"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIANER",
        canonical: "RADIANS",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIANES",
        canonical: "RADIANS",
        languages: &["es"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIANOS",
        canonical: "RADIANS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIANTI",
        canonical: "RADIANS",
        languages: &["it"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIANY",
        canonical: "RADIANS",
        languages: &["pl"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADIÁN",
        canonical: "RADIANS",
        languages: &["hu"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "RADQ",
        canonical: "SQRT",
        languages: &["it"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "RADQ.PI.GRECO",
        canonical: "SQRTPI",
        languages: &["it"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "RADYAN",
        canonical: "RADIANS",
        languages: &["tr"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "RAIZ",
        canonical: "SQRT",
        languages: &["es", "pt-BR"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "RAIZ2PI",
        canonical: "SQRTPI",
        languages: &["es"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "RAIZPI",
        canonical: "SQRTPI",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "RAIZQ",
        canonical: "SQRT",
        languages: &["pt"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "RAJA",
        canonical: "GESTEP",
        languages: &["fi"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "RALÅN",
        canonical: "ISPMT",
        languages: &["sv"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "RANG",
        canonical: "RANK",
        languages: &["de", "fr", "nb", "nl"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "RANG.EGY",
        canonical: "RANK.EQ",
        languages: &["hu"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "RANG.EKV",
        canonical: "RANK.EQ",
        languages: &["nb"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "RANG.GELIJK",
        canonical: "RANK.EQ",
        languages: &["nl"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "RANG.GEMIDDELDE",
        canonical: "RANK.AVG",
        languages: &["nl"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "RANG.GJSN",
        canonical: "RANK.AVG",
        languages: &["nb"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "RANG.GLEICH",
        canonical: "RANK.EQ",
        languages: &["de"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "RANG.MITTELW",
        canonical: "RANK.AVG",
        languages: &["de"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "RANG.POURCENTAGE",
        canonical: "PERCENTRANK",
        languages: &["fr"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "RANG.POURCENTAGE.EXCLURE",
        canonical: "PERCENTRANK.EXC",
        languages: &["fr"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "RANG.POURCENTAGE.INCLURE",
        canonical: "PERCENTRANK.INC",
        languages: &["fr"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "RANG.ÁTL",
        canonical: "RANK.AVG",
        languages: &["hu"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "RANGMEMBRECUBE",
        canonical: "CUBERANKEDMEMBER",
        languages: &["fr"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "RANGO",
        canonical: "RANK",
        languages: &["it"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "RANGO.EQ",
        canonical: "RANK.EQ",
        languages: &["it"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "RANGO.MEDIA",
        canonical: "RANK.AVG",
        languages: &["it"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "RANGO.PERCENTIL",
        canonical: "PERCENTRANK",
        languages: &["es"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "RANGO.PERCENTIL.EXC",
        canonical: "PERCENTRANK.EXC",
        languages: &["es"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "RANGO.PERCENTIL.INC",
        canonical: "PERCENTRANK.INC",
        languages: &["es"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "RANK.EŞİT",
        canonical: "RANK.EQ",
        languages: &["tr"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "RANK.ORT",
        canonical: "RANK.AVG",
        languages: &["tr"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "RANNUITET",
        canonical: "IPMT",
        languages: &["nb"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "RASTGELEARADA",
        canonical: "RANDBETWEEN",
        languages: &["tr"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "RATA",
        canonical: "PMT",
        languages: &["it"],
    },
    // MS: excel/functions/rtd-function
    LocalizedFunctionAlias {
        localized: "RDTR",
        canonical: "RTD",
        languages: &["es"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "REALISERT.AVKASTNING",
        canonical: "RRI",
        languages: &["nb"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "RECEBER",
        canonical: "RECEIVED",
        languages: &["pt"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "RECHERCHE",
        canonical: "LOOKUP",
        languages: &["fr"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "RECHERCHEH",
        canonical: "HLOOKUP",
        languages: &["fr"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "RECHERCHEV",
        canonical: "VLOOKUP",
        languages: &["fr"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "RECHTS",
        canonical: "RIGHT",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "RECHTSB",
        canonical: "RIGHTB",
        languages: &["de", "nl"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "RECUENTOCONJUNTOCUBO",
        canonical: "CUBESETCOUNT",
        languages: &["es"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "REDOND.MULT",
        canonical: "MROUND",
        languages: &["es"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "REDONDEA.IMPAR",
        canonical: "ODD",
        languages: &["es"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "REDONDEA.PAR",
        canonical: "EVEN",
        languages: &["es"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "REDONDEAR",
        canonical: "ROUND",
        languages: &["es"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "REDONDEAR.MAS",
        canonical: "ROUNDUP",
        languages: &["es"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "REDONDEAR.MENOS",
        canonical: "ROUNDDOWN",
        languages: &["es"],
    },
    // MS: excel/functions/reduce-function
    LocalizedFunctionAlias {
        localized: "REDUSER",
        canonical: "REDUCE",
        languages: &["nb"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "REEMPLAZAR",
        canonical: "REPLACE",
        languages: &["es"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "REEMPLAZARB",
        canonical: "REPLACEB",
        languages: &["es"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "REGBŁSTD",
        canonical: "STEYX",
        languages: &["pl"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "REGEXPP",
        canonical: "LOGEST",
        languages: &["pl"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "REGEXPW",
        canonical: "GROWTH",
        languages: &["pl"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "REGLINP",
        canonical: "LINEST",
        languages: &["pl"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "REGLINW",
        canonical: "TREND",
        languages: &["pl"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "REGR.LIN",
        canonical: "LINEST",
        languages: &["it"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "REGR.LOG",
        canonical: "LOGEST",
        languages: &["it"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "REMPLACER",
        canonical: "REPLACE",
        languages: &["fr"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "REMPLACERB",
        canonical: "REPLACEB",
        languages: &["fr"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "REND",
        canonical: "YIELD",
        languages: &["it"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "REND.DCOUPON.IRREG",
        canonical: "ODDLYIELD",
        languages: &["fr"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "REND.DISCONTO",
        canonical: "YIELDDISC",
        languages: &["nl"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "REND.PCOUPON.IRREG",
        canonical: "ODDFYIELD",
        languages: &["fr"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "REND.PRIMO.IRR",
        canonical: "ODDFYIELD",
        languages: &["it"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "REND.SCAD",
        canonical: "YIELDMAT",
        languages: &["it"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "REND.TITOLI.SCONT",
        canonical: "YIELDDISC",
        languages: &["it"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "REND.ULTIMO.IRR",
        canonical: "ODDLYIELD",
        languages: &["it"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "REND.VERVAL",
        canonical: "YIELDMAT",
        languages: &["nl"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "RENDEMENT",
        canonical: "YIELD",
        languages: &["nl"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "RENDEMENT.BON.TRESOR",
        canonical: "TBILLYIELD",
        languages: &["fr"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "RENDEMENT.SIMPLE",
        canonical: "YIELDDISC",
        languages: &["fr"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "RENDEMENT.TITRE",
        canonical: "YIELD",
        languages: &["fr"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "RENDEMENT.TITRE.ECHEANCE",
        canonical: "YIELDMAT",
        languages: &["fr"],
    },
    // MS: excel/functions/sortby-function
    LocalizedFunctionAlias {
        localized: "RENDEZÉS.ALAP.SZERINT",
        canonical: "SORTBY",
        languages: &["hu"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "RENDITE",
        canonical: "YIELD",
        languages: &["de"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "RENDITEDIS",
        canonical: "YIELDDISC",
        languages: &["de"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "RENDITEFÄLL",
        canonical: "YIELDMAT",
        languages: &["de"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "RENDTO",
        canonical: "YIELD",
        languages: &["es"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "RENDTO.DESC",
        canonical: "YIELDDISC",
        languages: &["es"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "RENDTO.PER.IRREGULAR.1",
        canonical: "ODDFYIELD",
        languages: &["es"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "RENDTO.PER.IRREGULAR.2",
        canonical: "ODDLYIELD",
        languages: &["es"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "RENDTO.VENCTO",
        canonical: "YIELDMAT",
        languages: &["es"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "RENS",
        canonical: "CLEAN",
        languages: &["da"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "RENSA",
        canonical: "TRIM",
        languages: &["sv"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "RENT.BS",
        canonical: "TBILLYIELD",
        languages: &["pl"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "RENT.DYSK",
        canonical: "YIELDDISC",
        languages: &["pl"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "RENT.EKW.BS",
        canonical: "TBILLEQ",
        languages: &["pl"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "RENT.OST.OKR",
        canonical: "ODDLYIELD",
        languages: &["pl"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "RENT.PIERW.OKR",
        canonical: "ODDFYIELD",
        languages: &["pl"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "RENT.WYKUP",
        canonical: "YIELDMAT",
        languages: &["pl"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "RENTE",
        canonical: "RATE",
        languages: &["da", "nb", "nl"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "RENTEFOD",
        canonical: "INTRATE",
        languages: &["da"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "RENTEPERCENTAGE",
        canonical: "INTRATE",
        languages: &["nl"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "RENTESATS",
        canonical: "INTRATE",
        languages: &["nb"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "RENTOWNOŚĆ",
        canonical: "YIELD",
        languages: &["pl"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "REP",
        canonical: "REPT",
        languages: &["sv"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "REPETIR",
        canonical: "REPT",
        languages: &["es", "pt"],
    },
    // MS: excel/functions/mod-function
    LocalizedFunctionAlias {
        localized: "RESIDUO",
        canonical: "MOD",
        languages: &["es"],
    },
    // MS: excel/functions/mod-function
    LocalizedFunctionAlias {
        localized: "REST",
        canonical: "MOD",
        languages: &["da", "de", "nb", "nl"],
    },
    // MS: excel/functions/mod-function
    LocalizedFunctionAlias {
        localized: "RESTO",
        canonical: "MOD",
        languages: &["it", "pt"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "RETTLINJE",
        canonical: "LINEST",
        languages: &["nb"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "RGP",
        canonical: "LINEST",
        languages: &["de"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "RICERCA",
        canonical: "SEARCH",
        languages: &["it"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "RICEV.SCAD",
        canonical: "RECEIVED",
        languages: &["it"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "RICHTING",
        canonical: "SLOPE",
        languages: &["nl"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "RIF.COLONNA",
        canonical: "COLUMN",
        languages: &["it"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "RIF.RIGA",
        canonical: "ROW",
        languages: &["it"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "RIGHE",
        canonical: "ROWS",
        languages: &["it"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "RIJ",
        canonical: "ROW",
        languages: &["nl"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "RIJEN",
        canonical: "ROWS",
        languages: &["nl"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "RIMPIAZZA",
        canonical: "REPLACE",
        languages: &["it"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "RIPETI",
        canonical: "REPT",
        languages: &["it"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "RIT.INVEST.EFFETT",
        canonical: "RRI",
        languages: &["it"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "RIVI",
        canonical: "ROW",
        languages: &["fi"],
    },
    // MS: excel/functions/torow-function
    LocalizedFunctionAlias {
        localized: "RIVIIN",
        canonical: "TOROW",
        languages: &["fi"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "RIVIT",
        canonical: "ROWS",
        languages: &["fi"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "RKARE",
        canonical: "RSQ",
        languages: &["tr"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "RKP",
        canonical: "LOGEST",
        languages: &["de"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "RKQ",
        canonical: "RSQ",
        languages: &["cs"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "RKV",
        canonical: "RSQ",
        languages: &["sv"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "RKVADRAT",
        canonical: "RSQ",
        languages: &["nb"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "RMZ",
        canonical: "PMT",
        languages: &["de"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "RNÉGYZET",
        canonical: "RSQ",
        languages: &["hu"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "ROCZ.PRZYCH",
        canonical: "DURATION",
        languages: &["pl"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "ROCZ.PRZYCH.M",
        canonical: "MDURATION",
        languages: &["pl"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "ROK",
        canonical: "YEAR",
        languages: &["cs", "pl"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "ROK360",
        canonical: "DAYS360",
        languages: &["cs"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "ROMAIN",
        canonical: "ROMAN",
        languages: &["fr"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "ROMANO",
        canonical: "ROMAN",
        languages: &["it", "pt", "pt-BR"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "ROMEINS",
        canonical: "ROMAN",
        languages: &["nl"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "ROMEN",
        canonical: "ROMAN",
        languages: &["tr"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "ROMERTAL",
        canonical: "ROMAN",
        languages: &["da"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "ROMERTALL",
        canonical: "ROMAN",
        languages: &["nb"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "ROT",
        canonical: "SQRT",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "ROTPI",
        canonical: "SQRTPI",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "ROZBALIT",
        canonical: "EXPAND",
        languages: &["cs"],
    },
    // MS: excel/functions/textsplit-function
    LocalizedFunctionAlias {
        localized: "ROZDĚLIT.TEXT",
        canonical: "TEXTSPLIT",
        languages: &["cs"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.BETA",
        canonical: "BETA.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.BETA.ODWR",
        canonical: "BETA.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.CHI",
        canonical: "CHISQ.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.CHI.ODWR",
        canonical: "CHISQ.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.CHI.ODWR.PS",
        canonical: "CHISQ.INV.RT",
        languages: &["pl"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.CHI.PS",
        canonical: "CHISQ.DIST.RT",
        languages: &["pl"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.DWUM",
        canonical: "BINOM.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.DWUM.ODWR",
        canonical: "BINOM.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.DWUM.PRZEC",
        canonical: "NEGBINOM.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.DWUM.ZAKRES",
        canonical: "BINOM.DIST.RANGE",
        languages: &["pl"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.EXP",
        canonical: "EXPON.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/f-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.F",
        canonical: "F.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/f-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.F.ODWR",
        canonical: "F.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/f-inv-rt-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.F.ODWR.PS",
        canonical: "F.INV.RT",
        languages: &["pl"],
    },
    // MS: excel/functions/f-dist-rt-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.F.PS",
        canonical: "F.DIST.RT",
        languages: &["pl"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.GAMMA",
        canonical: "GAMMA.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/gamma-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.GAMMA.ODWR",
        canonical: "GAMMA.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.HIPERGEOM",
        canonical: "HYPGEOM.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.LOG",
        canonical: "LOGNORM.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.LOG.ODWR",
        canonical: "LOGNORM.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.NORMALNY",
        canonical: "NORM.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.NORMALNY.ODWR",
        canonical: "NORM.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.NORMALNY.S",
        canonical: "NORM.S.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.NORMALNY.S.ODWR",
        canonical: "NORM.S.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.POISSON",
        canonical: "POISSON.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.T",
        canonical: "T.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.T.DS",
        canonical: "T.DIST.2T",
        languages: &["pl"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.T.ODWR",
        canonical: "T.INV",
        languages: &["pl"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.T.ODWR.DS",
        canonical: "T.INV.2T",
        languages: &["pl"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.T.PS",
        canonical: "T.DIST.RT",
        languages: &["pl"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁ.WEIBULL",
        canonical: "WEIBULL.DIST",
        languages: &["pl"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.BETA",
        canonical: "BETADIST",
        languages: &["pl"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.BETA.ODW",
        canonical: "BETAINV",
        languages: &["pl"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.CHI",
        canonical: "CHIDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.CHI.ODW",
        canonical: "CHIINV",
        languages: &["pl"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.DWUM",
        canonical: "BINOMDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.DWUM.PRZEC",
        canonical: "NEGBINOMDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.EXP",
        canonical: "EXPONDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/fdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.F",
        canonical: "FDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/finv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.F.ODW",
        canonical: "FINV",
        languages: &["pl"],
    },
    // MS: excel/functions/fisher-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.FISHER",
        canonical: "FISHER",
        languages: &["pl"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.FISHER.ODW",
        canonical: "FISHERINV",
        languages: &["pl"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.GAMMA",
        canonical: "GAMMADIST",
        languages: &["pl"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.GAMMA.ODW",
        canonical: "GAMMAINV",
        languages: &["pl"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.HIPERGEOM",
        canonical: "HYPGEOMDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/gammaln-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.LIN.GAMMA",
        canonical: "GAMMALN",
        languages: &["pl"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.LIN.GAMMA.DOKŁ",
        canonical: "GAMMALN.PRECISE",
        languages: &["pl"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.LOG",
        canonical: "LOGNORMDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.LOG.ODW",
        canonical: "LOGINV",
        languages: &["pl"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.NORMALNY",
        canonical: "NORMDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/norminv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.NORMALNY.ODW",
        canonical: "NORMINV",
        languages: &["pl"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.NORMALNY.S",
        canonical: "NORMSDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.NORMALNY.S.ODW",
        canonical: "NORMSINV",
        languages: &["pl"],
    },
    // MS: excel/functions/poisson-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.POISSON",
        canonical: "POISSON",
        languages: &["pl"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.T",
        canonical: "TDIST",
        languages: &["pl"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.T.ODW",
        canonical: "TINV",
        languages: &["pl"],
    },
    // MS: excel/functions/weibull-function
    LocalizedFunctionAlias {
        localized: "ROZKŁAD.WEIBULL",
        canonical: "WEIBULL",
        languages: &["pl"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "ROZSZERZ",
        canonical: "EXPAND",
        languages: &["pl"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "RQ",
        canonical: "RSQ",
        languages: &["it"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "RQUAD",
        canonical: "RSQ",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "RRÉSZLET",
        canonical: "IPMT",
        languages: &["hu"],
    },
    // MS: excel/functions/rtd-function
    LocalizedFunctionAlias {
        localized: "RTG",
        canonical: "RTD",
        languages: &["nl"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "RUND.NED",
        canonical: "ROUNDDOWN",
        languages: &["da"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "RUNDA.NER",
        canonical: "FLOOR",
        languages: &["sv"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "RUNDA.NER.EXAKT",
        canonical: "FLOOR.PRECISE",
        languages: &["sv"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "RUNDA.NER.MATEMATISKT",
        canonical: "FLOOR.MATH",
        languages: &["sv"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "RUNDA.UPP",
        canonical: "CEILING",
        languages: &["sv"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "RUNDA.UPP.EXAKT",
        canonical: "CEILING.PRECISE",
        languages: &["sv"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "RUNDA.UPP.MATEMATISKT",
        canonical: "CEILING.MATH",
        languages: &["sv"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "RUNDEN",
        canonical: "ROUND",
        languages: &["de"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "RYDD",
        canonical: "CLEAN",
        languages: &["nb"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "RZYMSKIE",
        canonical: "ROMAN",
        languages: &["pl"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "RÁTA",
        canonical: "RATE",
        languages: &["hu"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "RÄNTA",
        canonical: "RATE",
        languages: &["sv"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "RÆKKE",
        canonical: "ROW",
        languages: &["da"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "RÆKKER",
        canonical: "ROWS",
        languages: &["da"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "RÉSZLET",
        canonical: "PMT",
        languages: &["hu"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "RÉSZÁTLAG",
        canonical: "TRIMMEAN",
        languages: &["hu"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "RÉSZÖSSZEG",
        canonical: "SUBTOTAL",
        languages: &["hu"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "RÓMAI",
        canonical: "ROMAN",
        languages: &["hu"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "RÓWNOW.STOPA.PROC",
        canonical: "RRI",
        languages: &["pl"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "RÓŻN.LICZB.ZESP",
        canonical: "IMSUB",
        languages: &["pl"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "RÖMISCH",
        canonical: "ROMAN",
        languages: &["de"],
    },
    // MS: excel/functions/n-function
    LocalizedFunctionAlias {
        localized: "S",
        canonical: "N",
        languages: &["hu", "tr"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "SAAT",
        canonical: "HOUR",
        languages: &["tr"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "SAATU.HINTA",
        canonical: "RECEIVED",
        languages: &["fi"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "SAK",
        canonical: "DEVSQ",
        languages: &["da"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "SAKNAS",
        canonical: "NA",
        languages: &["sv"],
    },
    // MS: excel/functions/delta-function
    LocalizedFunctionAlias {
        localized: "SAMA.ARVO",
        canonical: "DELTA",
        languages: &["fi"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "SAMENG.RENTE",
        canonical: "ACCRINT",
        languages: &["nl"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "SAMENG.RENTE.V",
        canonical: "ACCRINTM",
        languages: &["nl"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "SAMLET.HOVEDSTOL",
        canonical: "CUMPRINC",
        languages: &["nb"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "SAMLET.RENTE",
        canonical: "CUMIPMT",
        languages: &["nb"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "SAMLING",
        canonical: "AGGREGATE",
        languages: &["da"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "SAMMAN",
        canonical: "CONCAT",
        languages: &["sv"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "SAMMANFOGA",
        canonical: "CONCATENATE",
        languages: &["sv"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "SAMMENKÆDNING",
        canonical: "CONCAT",
        languages: &["da"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "SAMMENLIGN",
        canonical: "MATCH",
        languages: &["da"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "SAMMENLIGNE",
        canonical: "MATCH",
        languages: &["nb"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "SANAL",
        canonical: "IMAGINARY",
        languages: &["tr"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "SANBAĞ_DEĞİŞKEN",
        canonical: "IMARGUMENT",
        languages: &["tr"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "SANBÖL",
        canonical: "IMDIV",
        languages: &["tr"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "SANCOS",
        canonical: "IMCOS",
        languages: &["tr"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "SANCOSH",
        canonical: "IMCOSH",
        languages: &["tr"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "SANCOT",
        canonical: "IMCOT",
        languages: &["tr"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "SANCSC",
        canonical: "IMCSC",
        languages: &["tr"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "SANCSCH",
        canonical: "IMCSCH",
        languages: &["tr"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "SAND",
        canonical: "TRUE",
        languages: &["da"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "SANDSYNLIGHED",
        canonical: "PROB",
        languages: &["da"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "SANEŞLENEK",
        canonical: "IMCONJUGATE",
        languages: &["tr"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "SANGERÇEK",
        canonical: "IMREAL",
        languages: &["tr"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "SANKAREKÖK",
        canonical: "IMSQRT",
        languages: &["tr"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "SANKUVVET",
        canonical: "IMPOWER",
        languages: &["tr"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "SANLN",
        canonical: "IMLN",
        languages: &["tr"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "SANLOG10",
        canonical: "IMLOG10",
        languages: &["tr"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "SANLOG2",
        canonical: "IMLOG2",
        languages: &["tr"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "SANMUTLAK",
        canonical: "IMABS",
        languages: &["tr"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "SANN",
        canonical: "TRUE",
        languages: &["nb"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "SANNOLIKHET",
        canonical: "PROB",
        languages: &["sv"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "SANNSYNLIG",
        canonical: "PROB",
        languages: &["nb"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "SANSEC",
        canonical: "IMSEC",
        languages: &["tr"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "SANSECH",
        canonical: "IMSECH",
        languages: &["tr"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "SANSIN",
        canonical: "IMSIN",
        languages: &["tr"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "SANSINH",
        canonical: "IMSINH",
        languages: &["tr"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "SANTAN",
        canonical: "IMTAN",
        languages: &["tr"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "SANTOPLA",
        canonical: "IMSUB",
        languages: &["tr"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "SANÇARP",
        canonical: "IMPRODUCT",
        languages: &["tr"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "SANÇIKAR",
        canonical: "IMSUM",
        languages: &["tr"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "SANÜS",
        canonical: "IMEXP",
        languages: &["tr"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SANİYE",
        canonical: "SECOND",
        languages: &["tr"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "SAPKARE",
        canonical: "DEVSQ",
        languages: &["tr"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "SARAKE",
        canonical: "COLUMN",
        languages: &["fi"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "SARAKKEET",
        canonical: "COLUMNS",
        languages: &["fi"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SARJA.SUMMA",
        canonical: "SERIESSUM",
        languages: &["fi"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "SATIR",
        canonical: "ROW",
        languages: &["tr"],
    },
    // MS: excel/functions/torow-function
    LocalizedFunctionAlias {
        localized: "SATIRA",
        canonical: "TOROW",
        languages: &["tr"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "SATIRSAY",
        canonical: "ROWS",
        languages: &["tr"],
    },
    // MS: excel/functions/chooserows-function
    LocalizedFunctionAlias {
        localized: "SATIRSEÇ",
        canonical: "CHOOSEROWS",
        languages: &["tr"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "SATUNNAISLUKU",
        canonical: "RAND",
        languages: &["fi"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "SATUNNAISLUKU.VÄLILTÄ",
        canonical: "RANDBETWEEN",
        languages: &["fi"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "SAYFA",
        canonical: "SHEET",
        languages: &["tr"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "SAYFALAR",
        canonical: "SHEETS",
        languages: &["tr"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "SAYIDEĞERİ",
        canonical: "NUMBERVALUE",
        languages: &["tr"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "SAYIDÜZENLE",
        canonical: "FIXED",
        languages: &["tr"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "SAYIYAÇEVİR",
        canonical: "VALUE",
        languages: &["tr"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "SAĞB",
        canonical: "RIGHTB",
        languages: &["tr"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "SAĞDAN",
        canonical: "RIGHT",
        languages: &["tr"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "SCARTO",
        canonical: "OFFSET",
        languages: &["it"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "SCEGLI",
        canonical: "CHOOSE",
        languages: &["it"],
    },
    // MS: excel/functions/choosecols-function
    LocalizedFunctionAlias {
        localized: "SCEGLI.COL",
        canonical: "CHOOSECOLS",
        languages: &["it"],
    },
    // MS: excel/functions/chooserows-function
    LocalizedFunctionAlias {
        localized: "SCEGLI.RIGA",
        canonical: "CHOOSEROWS",
        languages: &["it"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "SCHAKELEN",
        canonical: "SWITCH",
        languages: &["nl"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "SCHATK.OBL",
        canonical: "TBILLEQ",
        languages: &["nl"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "SCHATK.PRIJS",
        canonical: "TBILLPRICE",
        languages: &["nl"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "SCHATK.REND",
        canonical: "TBILLYIELD",
        languages: &["nl"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "SCHEEFHEID",
        canonical: "SKEW",
        languages: &["nl"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "SCHEEFHEID.P",
        canonical: "SKEW.P",
        languages: &["nl"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "SCHIEFE",
        canonical: "SKEW",
        languages: &["de"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "SCHIEFE.P",
        canonical: "SKEW.P",
        languages: &["de"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "SDA",
        canonical: "SYD",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "SE",
        canonical: "IF",
        languages: &["it", "pt", "pt-BR"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "SE.ERRO",
        canonical: "IFERROR",
        languages: &["pt"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "SE.ERRORE",
        canonical: "IFERROR",
        languages: &["it"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "SE.NON.DISP.",
        canonical: "IFNA",
        languages: &["it"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "SE.S",
        canonical: "IFS",
        languages: &["pt"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "SEC.LICZBY.ZESP",
        canonical: "IMSEC",
        languages: &["pl"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "SECH.LICZBY.ZESP",
        canonical: "IMSECH",
        languages: &["pl"],
    },
    // MS: excel/functions/sech-function
    LocalizedFunctionAlias {
        localized: "SECHYP",
        canonical: "SECH",
        languages: &["de"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SECONDE",
        canonical: "SECOND",
        languages: &["fr", "nl"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SECONDO",
        canonical: "SECOND",
        languages: &["it"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "SEERRO",
        canonical: "IFERROR",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "SEG.TEXTO",
        canonical: "MID",
        languages: &["pt"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "SEG.TEXTOB",
        canonical: "MIDB",
        languages: &["pt"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "SEGNO",
        canonical: "SIGN",
        languages: &["it"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SEGUNDO",
        canonical: "SECOND",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/sec-function
    LocalizedFunctionAlias {
        localized: "SEK",
        canonical: "SEC",
        languages: &["da", "fi", "nb"],
    },
    // MS: excel/functions/sech-function
    LocalizedFunctionAlias {
        localized: "SEKH",
        canonical: "SECH",
        languages: &["da", "fi", "sv"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SEKUND",
        canonical: "SECOND",
        languages: &["nb"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SEKUNDA",
        canonical: "SECOND",
        languages: &["cs", "pl"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SEKUNDE",
        canonical: "SECOND",
        languages: &["de"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "SEKUNNIT",
        canonical: "SECOND",
        languages: &["fi"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "SELECIONAR",
        canonical: "CHOOSE",
        languages: &["pt"],
    },
    // MS: excel/functions/sin-function
    LocalizedFunctionAlias {
        localized: "SEN",
        canonical: "SIN",
        languages: &["it", "pt", "pt-BR"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "SEND",
        canonical: "IFNA",
        languages: &["pt"],
    },
    // MS: excel/functions/sinh-function
    LocalizedFunctionAlias {
        localized: "SENH",
        canonical: "SINH",
        languages: &["it", "pt", "pt-BR"],
    },
    // MS: excel/functions/sin-function
    LocalizedFunctionAlias {
        localized: "SENO",
        canonical: "SIN",
        languages: &["es"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "SENÃODISP",
        canonical: "IFNA",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "SERIE.JOUR.OUVRE",
        canonical: "WORKDAY",
        languages: &["fr"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "SERIE.JOUR.OUVRE.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["fr"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SERIESUM",
        canonical: "SERIESSUM",
        languages: &["da"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SERIESUMMA",
        canonical: "SERIESSUM",
        languages: &["sv"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "SERVICEWEB",
        canonical: "WEBSERVICE",
        languages: &["fr"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "SERVIZIO.WEB",
        canonical: "WEBSERVICE",
        languages: &["it"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "SERVIÇOWEB",
        canonical: "WEBSERVICE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "SERİAY",
        canonical: "EOMONTH",
        languages: &["tr"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "SERİTARİH",
        canonical: "EDATE",
        languages: &["tr"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SERİTOPLA",
        canonical: "SERIESSUM",
        languages: &["tr"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "SES",
        canonical: "IFS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "SES",
        canonical: "PHONETIC",
        languages: &["tr"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "SET.CUBO",
        canonical: "CUBESET",
        languages: &["it"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "SFF",
        canonical: "GCD",
        languages: &["nb"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "SI",
        canonical: "IF",
        languages: &["es", "fr"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "SI.CONDITIONS",
        canonical: "IFS",
        languages: &["fr"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "SI.CONJUNTO",
        canonical: "IFS",
        languages: &["es"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "SI.ERROR",
        canonical: "IFERROR",
        languages: &["es"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "SI.MULTIPLE",
        canonical: "SWITCH",
        languages: &["fr"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "SI.ND",
        canonical: "IFNA",
        languages: &["es"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "SI.NON.DISP",
        canonical: "IFNA",
        languages: &["fr"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "SIERREUR",
        canonical: "IFERROR",
        languages: &["fr"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "SIFECHA",
        canonical: "DATEDIF",
        languages: &["es"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "SIGNE",
        canonical: "SIGN",
        languages: &["fr"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "SIGNO",
        canonical: "SIGN",
        languages: &["es"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "SIIRTYMÄ",
        canonical: "OFFSET",
        languages: &["fi"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "SIIVOA",
        canonical: "CLEAN",
        languages: &["fi"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "SIKLIK",
        canonical: "FREQUENCY",
        languages: &["tr"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "SILNIA",
        canonical: "FACT",
        languages: &["pl"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "SILNIA.DWUKR",
        canonical: "FACTDOUBLE",
        languages: &["pl"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "SIN.LICZBY.ZESP",
        canonical: "IMSIN",
        languages: &["pl"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "SINAL",
        canonical: "SIGN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "SINH.LICZBY.ZESP",
        canonical: "IMSINH",
        languages: &["pl"],
    },
    // MS: excel/functions/sinh-function
    LocalizedFunctionAlias {
        localized: "SINHYP",
        canonical: "SINH",
        languages: &["de"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "SINISTRA",
        canonical: "LEFT",
        languages: &["it"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "SINISTRAB",
        canonical: "LEFTB",
        languages: &["it"],
    },
    // MS: excel/functions/sort-function
    LocalizedFunctionAlias {
        localized: "SIRALA",
        canonical: "SORT",
        languages: &["tr"],
    },
    // MS: excel/functions/sortby-function
    LocalizedFunctionAlias {
        localized: "SIRALAÖLÇÜT",
        canonical: "SORTBY",
        languages: &["tr"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "SISÄINEN.KORKO",
        canonical: "IRR",
        languages: &["fi"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "SISÄINEN.KORKO.JAKSOTON",
        canonical: "XIRR",
        languages: &["fi"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "SKIFT",
        canonical: "SWITCH",
        languages: &["da"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "SKJEVFORDELING",
        canonical: "SKEW",
        languages: &["nb"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "SKJEVFORDELING.P",
        canonical: "SKEW.P",
        languages: &["nb"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "SKJÆRINGSPUNKT",
        canonical: "INTERCEPT",
        languages: &["nb"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "SKOŚNOŚĆ",
        canonical: "SKEW",
        languages: &["pl"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "SKOŚNOŚĆ.P",
        canonical: "SKEW.P",
        languages: &["pl"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "SKÄRNINGSPUNKT",
        canonical: "INTERCEPT",
        languages: &["sv"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "SKÆRING",
        canonical: "INTERCEPT",
        languages: &["da"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "SKÆVHED",
        canonical: "SKEW",
        languages: &["da"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "SKÆVHED.P",
        canonical: "SKEW.P",
        languages: &["da"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "SLOUPCE",
        canonical: "COLUMNS",
        languages: &["cs"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "SLOUPEC",
        canonical: "COLUMN",
        languages: &["cs"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "SLSTEG",
        canonical: "GESTEP",
        languages: &["sv"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "SLUMP",
        canonical: "RAND",
        languages: &["sv"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "SLUMP.MELLAN",
        canonical: "RANDBETWEEN",
        languages: &["sv"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "SLUMPMELLEM",
        canonical: "RANDBETWEEN",
        languages: &["da"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "SLUT.PÅ.MÅNED",
        canonical: "EOMONTH",
        languages: &["da"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "SLUTMÅNAD",
        canonical: "EOMONTH",
        languages: &["sv"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "SLUTTVERDI",
        canonical: "FV",
        languages: &["nb"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "SLUTVÄRDE",
        canonical: "FV",
        languages: &["sv"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "SLÅ.OP",
        canonical: "LOOKUP",
        languages: &["da"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "SLÅ.OPP",
        canonical: "LOOKUP",
        languages: &["nb"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "SMODCH",
        canonical: "STDEVP",
        languages: &["cs"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "SMODCH.P",
        canonical: "STDEV.P",
        languages: &["cs"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "SMODCH.VÝBĚR",
        canonical: "STDEV",
        languages: &["cs"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "SMODCH.VÝBĚR.S",
        canonical: "STDEV.S",
        languages: &["cs"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "SMÅ",
        canonical: "LOWER",
        languages: &["nb"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "SNEDHET",
        canonical: "SKEW",
        languages: &["sv"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "SNEDHET.P",
        canonical: "SKEW.P",
        languages: &["sv"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "SNIJPUNT",
        canonical: "INTERCEPT",
        languages: &["nl"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "SOGLIA",
        canonical: "GESTEP",
        languages: &["it"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "SOKSZOR",
        canonical: "REPT",
        languages: &["hu"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "SOLB",
        canonical: "LEFTB",
        languages: &["tr"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "SOLDAN",
        canonical: "LEFT",
        languages: &["tr"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "SOLU",
        canonical: "CELL",
        languages: &["fi"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SOM",
        canonical: "SUM",
        languages: &["nl"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SOM.ALS",
        canonical: "SUMIF",
        languages: &["nl"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SOM.MACHTREEKS",
        canonical: "SERIESSUM",
        languages: &["nl"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SOM.X2MINY2",
        canonical: "SUMX2MY2",
        languages: &["nl"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SOM.X2PLUSY2",
        canonical: "SUMX2PY2",
        languages: &["nl"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SOM.XMINY.2",
        canonical: "SUMXMY2",
        languages: &["nl"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SOMA",
        canonical: "SUM",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SOMA.SE",
        canonical: "SUMIF",
        languages: &["pt"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SOMA.SE.S",
        canonical: "SUMIFS",
        languages: &["pt"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SOMAQUAD",
        canonical: "SUMSQ",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SOMARPRODUTO",
        canonical: "SUMPRODUCT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SOMARQUAD",
        canonical: "SUMSQ",
        languages: &["pt"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SOMASE",
        canonical: "SUMIF",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SOMASEQUÊNCIA",
        canonical: "SERIESSUM",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SOMASES",
        canonical: "SUMIFS",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SOMASÉRIE",
        canonical: "SERIESSUM",
        languages: &["pt"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SOMAX2DY2",
        canonical: "SUMX2MY2",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SOMAX2SY2",
        canonical: "SUMX2PY2",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SOMAXMY2",
        canonical: "SUMXMY2",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SOMMA",
        canonical: "SUM",
        languages: &["it"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SOMMA.DIFF.Q",
        canonical: "SUMX2MY2",
        languages: &["it"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SOMMA.PIÙ.SE",
        canonical: "SUMIFS",
        languages: &["it"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SOMMA.Q",
        canonical: "SUMSQ",
        languages: &["it"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SOMMA.Q.DIFF",
        canonical: "SUMXMY2",
        languages: &["it"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SOMMA.SE",
        canonical: "SUMIF",
        languages: &["it"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SOMMA.SERIE",
        canonical: "SERIESSUM",
        languages: &["it"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SOMMA.SOMMA.Q",
        canonical: "SUMX2PY2",
        languages: &["it"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SOMME",
        canonical: "SUM",
        languages: &["fr"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SOMME.CARRES",
        canonical: "SUMSQ",
        languages: &["fr"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "SOMME.CARRES.ECARTS",
        canonical: "DEVSQ",
        languages: &["fr"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SOMME.SERIES",
        canonical: "SERIESSUM",
        languages: &["fr"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SOMME.SI",
        canonical: "SUMIF",
        languages: &["fr"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SOMME.SI.ENS",
        canonical: "SUMIFS",
        languages: &["fr"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SOMME.X2MY2",
        canonical: "SUMX2MY2",
        languages: &["fr"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SOMME.X2PY2",
        canonical: "SUMX2PY2",
        languages: &["fr"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SOMME.XMY2",
        canonical: "SUMXMY2",
        languages: &["fr"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SOMMEN.ALS",
        canonical: "SUMIFS",
        languages: &["nl"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SOMMEPROD",
        canonical: "SUMPRODUCT",
        languages: &["fr"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SOMPRODUCT",
        canonical: "SUMPRODUCT",
        languages: &["nl"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "SONRAKİMETİN",
        canonical: "TEXTAFTER",
        languages: &["tr"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "SOR",
        canonical: "ROW",
        languages: &["hu"],
    },
    // MS: excel/functions/sort-function
    LocalizedFunctionAlias {
        localized: "SORBA.RENDEZ",
        canonical: "SORT",
        languages: &["hu"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "SOROK",
        canonical: "ROWS",
        languages: &["hu"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "SORSZÁM",
        canonical: "RANK",
        languages: &["hu"],
    },
    // MS: excel/functions/sortby-function
    LocalizedFunctionAlias {
        localized: "SORTEREN.OP",
        canonical: "SORTBY",
        languages: &["nl"],
    },
    // MS: excel/functions/sortby-function
    LocalizedFunctionAlias {
        localized: "SORTIERENNACH",
        canonical: "SORTBY",
        languages: &["de"],
    },
    // MS: excel/functions/sortby-function
    LocalizedFunctionAlias {
        localized: "SORTÉR.EFTER",
        canonical: "SORTBY",
        languages: &["da"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SORÖSSZEG",
        canonical: "SERIESSUM",
        languages: &["hu"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "SOSTITUISCI",
        canonical: "SUBSTITUTE",
        languages: &["it"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "SOSTITUISCI.B",
        canonical: "REPLACEB",
        languages: &["it"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "SOUS.TOTAL",
        canonical: "SUBTOTAL",
        languages: &["fr"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "SOUČHODNOTA",
        canonical: "PV",
        languages: &["cs"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "SOUČIN",
        canonical: "PRODUCT",
        languages: &["cs"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "SOUČIN.MATIC",
        canonical: "MMULT",
        languages: &["cs"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SOUČIN.SKALÁRNÍ",
        canonical: "SUMPRODUCT",
        languages: &["cs"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "SPALTE",
        canonical: "COLUMN",
        languages: &["de"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "SPALTEN",
        canonical: "COLUMNS",
        languages: &["de"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "SPATIES.WISSEN",
        canonical: "TRIM",
        languages: &["nl"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "SPRAWDŹ.PRÓG",
        canonical: "GESTEP",
        languages: &["pl"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "SPRZĘŻ.LICZBY.ZESP",
        canonical: "IMCONJUGATE",
        languages: &["pl"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "SPŁAC.KAPIT",
        canonical: "CUMPRINC",
        languages: &["pl"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "SPŁAC.ODS",
        canonical: "CUMIPMT",
        languages: &["pl"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "SQ",
        canonical: "DEVSQ",
        languages: &["hu"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "SROVNAT.SVISLE",
        canonical: "VSTACK",
        languages: &["cs"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "SROVNAT.VODOROVNĚ",
        canonical: "HSTACK",
        languages: &["cs"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "SSVXEKV",
        canonical: "TBILLEQ",
        languages: &["sv"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "SSVXPRIS",
        canonical: "TBILLPRICE",
        languages: &["sv"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "SSVXRÄNTA",
        canonical: "TBILLYIELD",
        languages: &["sv"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "STABW",
        canonical: "STDEV",
        languages: &["de"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "STABW.N",
        canonical: "STDEV.P",
        languages: &["de"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "STABW.S",
        canonical: "STDEV.S",
        languages: &["de"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "STABWA",
        canonical: "STDEVA",
        languages: &["de"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "STABWN",
        canonical: "STDEVP",
        languages: &["de"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "STABWNA",
        canonical: "STDEVPA",
        languages: &["de"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "STACK.VERT",
        canonical: "VSTACK",
        languages: &["it"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "STAND.FOUT.YX",
        canonical: "STEYX",
        languages: &["nl"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "STAND.NORM.INV",
        canonical: "NORMSINV",
        languages: &["nl"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "STAND.NORM.VERD",
        canonical: "NORMSDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "STANDARD.NORM.FORDELING",
        canonical: "NORM.S.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "STANDARD.NORM.INV",
        canonical: "NORM.S.INV",
        languages: &["da"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "STANDARDFEIL",
        canonical: "STEYX",
        languages: &["nb"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "STANDARDISER",
        canonical: "STANDARDIZE",
        languages: &["da"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "STANDARDISERA",
        canonical: "STANDARDIZE",
        languages: &["sv"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "STANDARDISIERUNG",
        canonical: "STANDARDIZE",
        languages: &["de"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "STANDARDNORMFORDELING",
        canonical: "NORMSDIST",
        languages: &["da"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "STANDARDNORMINV",
        canonical: "NORMSINV",
        languages: &["da"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "STANDARTLAŞTIRMA",
        canonical: "STANDARDIZE",
        languages: &["tr"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "STANDNORMINV",
        canonical: "NORMSINV",
        languages: &["de"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "STANDNORMVERT",
        canonical: "NORMSDIST",
        languages: &["de"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "STATSOBLIGATION",
        canonical: "TBILLEQ",
        languages: &["da"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "STATSOBLIGATION.AFKAST",
        canonical: "TBILLYIELD",
        languages: &["da"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "STATSOBLIGATION.KURS",
        canonical: "TBILLPRICE",
        languages: &["da"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "STDAFV",
        canonical: "STDEV",
        languages: &["da"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "STDAFV.P",
        canonical: "STDEV.P",
        languages: &["da"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "STDAFV.S",
        canonical: "STDEV.S",
        languages: &["da"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "STDAFVP",
        canonical: "STDEVP",
        languages: &["da"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "STDAFVPV",
        canonical: "STDEVPA",
        languages: &["da"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "STDAFVV",
        canonical: "STDEVA",
        languages: &["da"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "STDAV",
        canonical: "STDEV",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "STDAV.P",
        canonical: "STDEV.P",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "STDAV.S",
        canonical: "STDEV.S",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "STDAVP",
        canonical: "STDEVP",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "STDAVVIKA",
        canonical: "STDEVA",
        languages: &["nb"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "STDAVVIKPA",
        canonical: "STDEVPA",
        languages: &["nb"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "STDFELYX",
        canonical: "STEYX",
        languages: &["sv"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "STDSAPMA",
        canonical: "STDEV",
        languages: &["tr"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "STDSAPMA.P",
        canonical: "STDEV.P",
        languages: &["tr"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "STDSAPMA.S",
        canonical: "STDEV.S",
        languages: &["tr"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "STDSAPMAA",
        canonical: "STDEVA",
        languages: &["tr"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "STDSAPMAS",
        canonical: "STDEVP",
        languages: &["tr"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "STDSAPMASA",
        canonical: "STDEVPA",
        languages: &["tr"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "STEIGUNG",
        canonical: "SLOPE",
        languages: &["de"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "STEJNÉ",
        canonical: "EXACT",
        languages: &["cs"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "STFEHLERYX",
        canonical: "STEYX",
        languages: &["de"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "STFYX",
        canonical: "STEYX",
        languages: &["da"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "STHIBAYX",
        canonical: "STEYX",
        languages: &["hu"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "STHYX",
        canonical: "STEYX",
        languages: &["tr"],
    },
    // MS: excel/functions/asc-function
    LocalizedFunctionAlias {
        localized: "STIGENDE",
        canonical: "ASC",
        languages: &["nb"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "STIGNING",
        canonical: "SLOPE",
        languages: &["da"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "STIGNINGSTALL",
        canonical: "SLOPE",
        languages: &["nb"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "STNORMELOSZL",
        canonical: "NORMSDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "STOPA.DYSK",
        canonical: "DISC",
        languages: &["pl"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "STOPA.PROC",
        canonical: "INTRATE",
        languages: &["pl"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "STOPNIE",
        canonical: "DEGREES",
        languages: &["pl"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "STOR.FORBOKSTAV",
        canonical: "PROPER",
        languages: &["nb"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "STORE",
        canonical: "UPPER",
        languages: &["nb"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "STORT.FORBOGSTAV",
        canonical: "PROPER",
        languages: &["da"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "STOS.PION",
        canonical: "VSTACK",
        languages: &["pl"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "STOS.POZ",
        canonical: "HSTACK",
        languages: &["pl"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "STP",
        canonical: "SLN",
        languages: &["fi"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "STRINGA.ESTRAI",
        canonical: "MID",
        languages: &["it"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "STUNDE",
        canonical: "HOUR",
        languages: &["de"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "STXT",
        canonical: "MID",
        languages: &["fr"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "STXTB",
        canonical: "MIDB",
        languages: &["fr"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "STÄDA",
        canonical: "CLEAN",
        languages: &["sv"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "STÖRSTA",
        canonical: "LARGE",
        languages: &["sv"],
    },
    // MS: excel/functions/max-function
    LocalizedFunctionAlias {
        localized: "STØRST",
        canonical: "MAX",
        languages: &["nb"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "STØRSTE",
        canonical: "LARGE",
        languages: &["da"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "STØRSTE.FÆLLES.DIVISOR",
        canonical: "GCD",
        languages: &["da"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "SUBST",
        canonical: "SUBSTITUTE",
        languages: &["pt"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "SUBSTITUE",
        canonical: "SUBSTITUTE",
        languages: &["fr"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "SUBSTITUEREN",
        canonical: "SUBSTITUTE",
        languages: &["nl"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "SUBSTITUIR",
        canonical: "REPLACE",
        languages: &["pt"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "SUBSTITUIR",
        canonical: "SUBSTITUTE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "SUBSTITUIRB",
        canonical: "REPLACEB",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "SUBTOTAAL",
        canonical: "SUBTOTAL",
        languages: &["nl"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "SUBTOTALE",
        canonical: "SUBTOTAL",
        languages: &["it"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "SUBTOTALES",
        canonical: "SUBTOTAL",
        languages: &["es"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SUCHEN",
        canonical: "SEARCH",
        languages: &["de"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SUCHENB",
        canonical: "SEARCHB",
        languages: &["de"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SUM.HVIS",
        canonical: "SUMIF",
        languages: &["da"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SUM.HVISER",
        canonical: "SUMIFS",
        languages: &["da"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SUMA",
        canonical: "SUM",
        languages: &["cs", "es", "pl"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SUMA.CUADRADOS",
        canonical: "SUMSQ",
        languages: &["es"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SUMA.ILOCZYNÓW",
        canonical: "SUMPRODUCT",
        languages: &["pl"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SUMA.JEŻELI",
        canonical: "SUMIF",
        languages: &["pl"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SUMA.KWADRATÓW",
        canonical: "SUMSQ",
        languages: &["pl"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "SUMA.LICZB.ZESP",
        canonical: "IMSUM",
        languages: &["pl"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SUMA.SERIES",
        canonical: "SERIESSUM",
        languages: &["es"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SUMA.SZER.POT",
        canonical: "SERIESSUM",
        languages: &["pl"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SUMA.WARUNKÓW",
        canonical: "SUMIFS",
        languages: &["pl"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SUMA.X2.M.Y2",
        canonical: "SUMX2MY2",
        languages: &["pl"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SUMA.X2.P.Y2",
        canonical: "SUMX2PY2",
        languages: &["pl"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SUMA.XMY.2",
        canonical: "SUMXMY2",
        languages: &["pl"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SUMA.ČTVERCŮ",
        canonical: "SUMSQ",
        languages: &["cs"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SUMAPRODUCTO",
        canonical: "SUMPRODUCT",
        languages: &["es"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SUMAR.SI",
        canonical: "SUMIF",
        languages: &["es"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SUMAR.SI.CONJUNTO",
        canonical: "SUMIFS",
        languages: &["es"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SUMAX2MASY2",
        canonical: "SUMX2PY2",
        languages: &["es"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SUMAX2MENOSY2",
        canonical: "SUMX2MY2",
        languages: &["es"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SUMAXMENOSY2",
        canonical: "SUMXMY2",
        languages: &["es"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SUMKV",
        canonical: "SUMSQ",
        languages: &["da"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SUMMA",
        canonical: "SUM",
        languages: &["fi", "sv"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SUMMA.JOS",
        canonical: "SUMIF",
        languages: &["fi"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SUMMA.JOS.JOUKKO",
        canonical: "SUMIFS",
        languages: &["fi"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SUMMA.OM",
        canonical: "SUMIF",
        languages: &["sv"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SUMMA.OMF",
        canonical: "SUMIFS",
        languages: &["sv"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SUMMAX2MY2",
        canonical: "SUMX2MY2",
        languages: &["sv"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SUMMAX2PY2",
        canonical: "SUMX2PY2",
        languages: &["sv"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SUMMAXMY2",
        canonical: "SUMXMY2",
        languages: &["sv"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SUMME",
        canonical: "SUM",
        languages: &["de"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SUMMENPRODUKT",
        canonical: "SUMPRODUCT",
        languages: &["de"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SUMMER",
        canonical: "SUM",
        languages: &["nb"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SUMMER.HVIS.SETT",
        canonical: "SUMIFS",
        languages: &["nb"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "SUMMER.REKKE",
        canonical: "SERIESSUM",
        languages: &["nb"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SUMMERHVIS",
        canonical: "SUMIF",
        languages: &["nb"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "SUMMERKVADRAT",
        canonical: "SUMSQ",
        languages: &["nb"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SUMMERPRODUKT",
        canonical: "SUMPRODUCT",
        languages: &["nb"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SUMMERX2MY2",
        canonical: "SUMX2MY2",
        languages: &["nb"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SUMMERX2PY2",
        canonical: "SUMX2PY2",
        languages: &["nb"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SUMMERXMY2",
        canonical: "SUMXMY2",
        languages: &["nb"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SUMMEWENN",
        canonical: "SUMIF",
        languages: &["de"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SUMMEWENNS",
        canonical: "SUMIFS",
        languages: &["de"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SUMMEX2MY2",
        canonical: "SUMX2MY2",
        languages: &["de"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SUMMEX2PY2",
        canonical: "SUMX2PY2",
        languages: &["de"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SUMMEXMY2",
        canonical: "SUMXMY2",
        languages: &["de"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SUMPRODUKT",
        canonical: "SUMPRODUCT",
        languages: &["da"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "SUMQUADABW",
        canonical: "DEVSQ",
        languages: &["de"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "SUMY.CZĘŚCIOWE",
        canonical: "SUBTOTAL",
        languages: &["pl"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "SUODATA.XML",
        canonical: "FILTERXML",
        languages: &["fi"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "SUP.SEUIL",
        canonical: "GESTEP",
        languages: &["fr"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "SUPPRESPACE",
        canonical: "TRIM",
        languages: &["fr"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "SUSTITUIR",
        canonical: "SUBSTITUTE",
        languages: &["es"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "SUUNTAUS",
        canonical: "TREND",
        languages: &["fi"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "SUURI",
        canonical: "LARGE",
        languages: &["fi"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "SUURIN.YHT.TEKIJÄ",
        canonical: "GCD",
        languages: &["fi"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "SVERWEIS",
        canonical: "VLOOKUP",
        languages: &["de"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "SVPLAN",
        canonical: "FVSCHEDULE",
        languages: &["nb"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "SVYHLEDAT",
        canonical: "VLOOKUP",
        languages: &["cs"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "SZELVÉNYIDŐ",
        canonical: "COUPDAYS",
        languages: &["hu"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "SZELVÉNYIDŐ.KEZDETTŐL",
        canonical: "COUPDAYBS",
        languages: &["hu"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "SZELVÉNYIDŐ.KIFIZETÉSTŐL",
        canonical: "COUPDAYSNC",
        languages: &["hu"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "SZELVÉNYSZÁM",
        canonical: "COUPNUM",
        languages: &["hu"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "SZESN.NA.DWÓJK",
        canonical: "HEX2BIN",
        languages: &["pl"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "SZESN.NA.DZIES",
        canonical: "HEX2DEC",
        languages: &["pl"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "SZESN.NA.ÓSM",
        canonical: "HEX2OCT",
        languages: &["pl"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "SZORHÁNYFAKT",
        canonical: "MULTINOMIAL",
        languages: &["hu"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "SZORZAT",
        canonical: "PRODUCT",
        languages: &["hu"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "SZORZATÖSSZEG",
        canonical: "SUMPRODUCT",
        languages: &["hu"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SZUKAJ.TEKST",
        canonical: "SEARCH",
        languages: &["pl"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SZUKAJ.TEKST.B",
        canonical: "SEARCHB",
        languages: &["pl"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "SZUM",
        canonical: "SUM",
        languages: &["hu"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "SZUMHA",
        canonical: "SUMIF",
        languages: &["hu"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "SZUMHATÖBB",
        canonical: "SUMIFS",
        languages: &["hu"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "SZUMX2BŐLY2",
        canonical: "SUMX2MY2",
        languages: &["hu"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "SZUMX2MEGY2",
        canonical: "SUMX2PY2",
        languages: &["hu"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "SZUMXBŐLY2",
        canonical: "SUMXMY2",
        languages: &["hu"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "SZÁMÉRTÉK",
        canonical: "NUMBERVALUE",
        languages: &["hu"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "SZÁZALÉKRANG",
        canonical: "PERCENTRANK",
        languages: &["hu"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "SZÁZALÉKRANG.KIZÁR",
        canonical: "PERCENTRANK.EXC",
        languages: &["hu"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "SZÁZALÉKRANG.TARTALMAZ",
        canonical: "PERCENTRANK.INC",
        languages: &["hu"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "SZÓR.M",
        canonical: "STDEV.S",
        languages: &["hu"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "SZÓR.S",
        canonical: "STDEV.P",
        languages: &["hu"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "SZÓRÁS",
        canonical: "STDEV",
        languages: &["hu"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "SZÓRÁSA",
        canonical: "STDEVA",
        languages: &["hu"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "SZÓRÁSP",
        canonical: "STDEVP",
        languages: &["hu"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "SZÓRÁSPA",
        canonical: "STDEVPA",
        languages: &["hu"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "SZÖVEG",
        canonical: "TEXT",
        languages: &["hu"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SZÖVEG.KERES",
        canonical: "SEARCH",
        languages: &["hu"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SZÖVEG.KERES2",
        canonical: "SEARCHB",
        languages: &["hu"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "SZÖVEG.TALÁL",
        canonical: "FIND",
        languages: &["hu"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "SZÖVEG.TALÁL2",
        canonical: "FINDB",
        languages: &["hu"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "SZÖVEGÖSSZEFŰZÉS",
        canonical: "TEXTJOIN",
        languages: &["hu"],
    },
    // MS: excel/functions/filter-function
    LocalizedFunctionAlias {
        localized: "SZŰRŐ",
        canonical: "FILTER",
        languages: &["hu"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "S_SAYI_ÜRET",
        canonical: "RAND",
        languages: &["tr"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "SÄUBERN",
        canonical: "CLEAN",
        languages: &["de"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SÖK",
        canonical: "SEARCH",
        languages: &["sv"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SÖKB",
        canonical: "SEARCHB",
        languages: &["sv"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SØG",
        canonical: "SEARCH",
        languages: &["da"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "SØGB",
        canonical: "SEARCHB",
        languages: &["da"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "SÜRE",
        canonical: "DURATION",
        languages: &["tr"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "SÜTUN",
        canonical: "COLUMN",
        languages: &["tr"],
    },
    // MS: excel/functions/tocol-function
    LocalizedFunctionAlias {
        localized: "SÜTUNA",
        canonical: "TOCOL",
        languages: &["tr"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "SÜTUNSAY",
        canonical: "COLUMNS",
        languages: &["tr"],
    },
    // MS: excel/functions/choosecols-function
    LocalizedFunctionAlias {
        localized: "SÜTUNSEÇ",
        canonical: "CHOOSECOLS",
        languages: &["tr"],
    },
    // MS: excel/functions/sin-function
    LocalizedFunctionAlias {
        localized: "SİN",
        canonical: "SIN",
        languages: &["tr"],
    },
    // MS: excel/functions/sinh-function
    LocalizedFunctionAlias {
        localized: "SİNH",
        canonical: "SINH",
        languages: &["tr"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "T.DAĞ",
        canonical: "T.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "T.DAĞ.2K",
        canonical: "T.DIST.2T",
        languages: &["tr"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.DAĞ.SAĞK",
        canonical: "T.DIST.RT",
        languages: &["tr"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "T.ELOSZL",
        canonical: "T.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "T.ELOSZLÁS",
        canonical: "TDIST",
        languages: &["hu"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "T.ELOSZLÁS.2SZ",
        canonical: "T.DIST.2T",
        languages: &["hu"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.ELOSZLÁS.JOBB",
        canonical: "T.DIST.RT",
        languages: &["hu"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "T.FORDELING",
        canonical: "T.DIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "T.FORDELING.2T",
        canonical: "T.DIST.2T",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.FORDELING.H",
        canonical: "T.DIST.RT",
        languages: &["nb"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.FORDELING.RT",
        canonical: "T.DIST.RT",
        languages: &["da"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "T.FÖRD",
        canonical: "T.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "T.FÖRD.2T",
        canonical: "T.DIST.2T",
        languages: &["sv"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.FÖRD.RT",
        canonical: "T.DIST.RT",
        languages: &["sv"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "T.INV.2S",
        canonical: "T.INV.2T",
        languages: &["de"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "T.INVERZ",
        canonical: "T.INV",
        languages: &["hu"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "T.INVERZ.2SZ",
        canonical: "T.INV.2T",
        languages: &["hu"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "T.JAKAUMA",
        canonical: "T.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "T.JAKAUMA.2S",
        canonical: "T.DIST.2T",
        languages: &["fi"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.JAKAUMA.OH",
        canonical: "T.DIST.RT",
        languages: &["fi"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "T.KÄÄNT",
        canonical: "T.INV",
        languages: &["fi"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "T.KÄÄNT.2S",
        canonical: "T.INV.2T",
        languages: &["fi"],
    },
    // MS: excel/functions/t-test-function
    LocalizedFunctionAlias {
        localized: "T.PRÓB",
        canonical: "T.TEST",
        languages: &["hu"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "T.PRÓBA",
        canonical: "TTEST",
        languages: &["hu"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "T.TERS",
        canonical: "T.INV",
        languages: &["tr"],
    },
    // MS: excel/functions/t-test-function
    LocalizedFunctionAlias {
        localized: "T.TESTI",
        canonical: "T.TEST",
        languages: &["fi"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "T.TOETS",
        canonical: "TTEST",
        languages: &["nl"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "T.VERD",
        canonical: "T.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "T.VERD",
        canonical: "TDIST",
        languages: &["nl"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "T.VERD.2T",
        canonical: "T.DIST.2T",
        languages: &["nl"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.VERD.RECHTS",
        canonical: "T.DIST.RT",
        languages: &["nl"],
    },
    // MS: excel/functions/t-dist-function
    LocalizedFunctionAlias {
        localized: "T.VERT",
        canonical: "T.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "T.VERT.2S",
        canonical: "T.DIST.2T",
        languages: &["de"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "T.VERT.RE",
        canonical: "T.DIST.RT",
        languages: &["de"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "TAAJUUS",
        canonical: "FREQUENCY",
        languages: &["fi"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "TABAN",
        canonical: "BASE",
        languages: &["tr"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "TABANAYUVARLA",
        canonical: "FLOOR",
        languages: &["tr"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "TABANAYUVARLA.DUYARLI",
        canonical: "FLOOR.PRECISE",
        languages: &["tr"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "TABANAYUVARLA.MATEMATİK",
        canonical: "FLOOR.MATH",
        languages: &["tr"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "TABLEAU.EN.TEXTE",
        canonical: "ARRAYTOTEXT",
        languages: &["fr"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "TABLICA.NA.TEKST",
        canonical: "ARRAYTOTEXT",
        languages: &["pl"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "TAG",
        canonical: "DAY",
        languages: &["de"],
    },
    // MS: excel/functions/take-function
    LocalizedFunctionAlias {
        localized: "TAG",
        canonical: "TAKE",
        languages: &["da"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "TAGE",
        canonical: "DAYS",
        languages: &["de"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "TAGE360",
        canonical: "DAYS360",
        languages: &["de"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "TAI",
        canonical: "OR",
        languages: &["fi"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "TAKSİT_SAYISI",
        canonical: "NPER",
        languages: &["tr"],
    },
    // MS: excel/functions/n-function
    LocalizedFunctionAlias {
        localized: "TAL",
        canonical: "N",
        languages: &["da"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "TALLVERDI",
        canonical: "NUMBERVALUE",
        languages: &["nb"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "TALVÄRDE",
        canonical: "NUMBERVALUE",
        languages: &["sv"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "TALVÆRDI",
        canonical: "NUMBERVALUE",
        languages: &["da"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "TAMSAYI",
        canonical: "INT",
        languages: &["tr"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "TAMİŞGÜNÜ",
        canonical: "NETWORKDAYS",
        languages: &["tr"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "TAMİŞGÜNÜ.ULUSL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["tr"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "TAN.LICZBY.ZESP",
        canonical: "IMTAN",
        languages: &["pl"],
    },
    // MS: excel/functions/tanh-function
    LocalizedFunctionAlias {
        localized: "TANHYP",
        canonical: "TANH",
        languages: &["de"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "TARİH",
        canonical: "DATE",
        languages: &["tr"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "TARİHSAYISI",
        canonical: "DATEVALUE",
        languages: &["tr"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "TASA",
        canonical: "RATE",
        languages: &["es"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "TASA.DESC",
        canonical: "DISC",
        languages: &["es"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "TASA.INT",
        canonical: "INTRATE",
        languages: &["es"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "TASA.NOMINAL",
        canonical: "NOMINAL",
        languages: &["es"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "TASSO",
        canonical: "RATE",
        languages: &["it"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "TASSO.INT",
        canonical: "INTRATE",
        languages: &["it"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "TASSO.SCONTO",
        canonical: "DISC",
        languages: &["it"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "TAULUKKO",
        canonical: "SHEET",
        languages: &["fi"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "TAULUKOT",
        canonical: "SHEETS",
        languages: &["fi"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "TAUX",
        canonical: "RATE",
        languages: &["fr"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "TAUX.EFFECTIF",
        canonical: "EFFECT",
        languages: &["fr"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "TAUX.ESCOMPTE",
        canonical: "DISC",
        languages: &["fr"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "TAUX.ESCOMPTE.R",
        canonical: "TBILLEQ",
        languages: &["fr"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "TAUX.INT.EQUIV",
        canonical: "RRI",
        languages: &["fr"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "TAUX.INTERET",
        canonical: "INTRATE",
        languages: &["fr"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "TAUX.NOMINAL",
        canonical: "NOMINAL",
        languages: &["fr"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "TAVANAYUVARLA",
        canonical: "CEILING",
        languages: &["tr"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "TAVANAYUVARLA.DUYARLI",
        canonical: "CEILING.PRECISE",
        languages: &["tr"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "TAVANAYUVARLA.MATEMATİK",
        canonical: "CEILING.MATH",
        languages: &["tr"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "TAXA",
        canonical: "RATE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "TAXAJURO",
        canonical: "RRI",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "TAXAJUROS",
        canonical: "INTRATE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "TBILLAVKASTNING",
        canonical: "TBILLYIELD",
        languages: &["nb"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "TBILLEKV",
        canonical: "TBILLEQ",
        languages: &["nb"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "TBILLKURS",
        canonical: "TBILLPRICE",
        languages: &["de"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "TBILLPRIS",
        canonical: "TBILLPRICE",
        languages: &["nb"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "TBILLRENDITE",
        canonical: "TBILLYIELD",
        languages: &["de"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "TBILLÄQUIV",
        canonical: "TBILLEQ",
        languages: &["de"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "TDAĞ",
        canonical: "TDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "TECKEN",
        canonical: "SIGN",
        languages: &["sv"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "TECKENKOD",
        canonical: "CHAR",
        languages: &["sv"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "TEGNKODE",
        canonical: "CHAR",
        languages: &["nb"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "TEIL",
        canonical: "MID",
        languages: &["de"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "TEILB",
        canonical: "MIDB",
        languages: &["de"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "TEILERGEBNIS",
        canonical: "SUBTOTAL",
        languages: &["de"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "TEK",
        canonical: "ODD",
        languages: &["tr"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "TEKEN",
        canonical: "CHAR",
        languages: &["nl"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "TEKMİ",
        canonical: "ISODD",
        languages: &["tr"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "TEKSDEĞER",
        canonical: "ODDLPRICE",
        languages: &["tr"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "TEKST",
        canonical: "TEXT",
        languages: &["da", "nb", "nl", "pl"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "TEKST.COMBINEREN",
        canonical: "TEXTJOIN",
        languages: &["nl"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "TEKST.KOMBINER",
        canonical: "TEXTJOIN",
        languages: &["da"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "TEKST.NA",
        canonical: "TEXTAFTER",
        languages: &["nl"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "TEKST.PRZED",
        canonical: "TEXTBEFORE",
        languages: &["pl"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "TEKST.SAMENV",
        canonical: "CONCAT",
        languages: &["nl"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "TEKST.SAMENVOEGEN",
        canonical: "CONCATENATE",
        languages: &["nl"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "TEKST.VOOR",
        canonical: "TEXTBEFORE",
        languages: &["nl"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "TEKSTI",
        canonical: "TEXT",
        languages: &["fi"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "TEKSTI.ENNEN",
        canonical: "TEXTBEFORE",
        languages: &["fi"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "TEKSTI.JÄLKEEN",
        canonical: "TEXTAFTER",
        languages: &["fi"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "TEKSTI.YHDISTÄ",
        canonical: "TEXTJOIN",
        languages: &["fi"],
    },
    // MS: excel/functions/textsplit-function
    LocalizedFunctionAlias {
        localized: "TEKSTINJAKO",
        canonical: "TEXTSPLIT",
        languages: &["fi"],
    },
    // MS: excel/functions/textsplit-function
    LocalizedFunctionAlias {
        localized: "TEKSTSPLIT",
        canonical: "TEXTSPLIT",
        languages: &["da"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "TEKSÖDEME",
        canonical: "ODDLYIELD",
        languages: &["tr"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "TEKYDEĞER",
        canonical: "ODDFPRICE",
        languages: &["tr"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "TEKYÖDEME",
        canonical: "ODDFYIELD",
        languages: &["tr"],
    },
    // MS: excel/functions/countblank-function
    LocalizedFunctionAlias {
        localized: "TELLBLANKE",
        canonical: "COUNTBLANK",
        languages: &["nb"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "TEMPO",
        canonical: "TIME",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "TEMPS",
        canonical: "TIME",
        languages: &["fr"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "TEMPSVAL",
        canonical: "TIMEVALUE",
        languages: &["fr"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "TEMİZ",
        canonical: "CLEAN",
        languages: &["tr"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "TENDANCE",
        canonical: "TREND",
        languages: &["fr"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "TENDENCIA",
        canonical: "TREND",
        languages: &["es"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "TENDENS",
        canonical: "TREND",
        languages: &["da"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "TENDENZA",
        canonical: "TREND",
        languages: &["it"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "TENDÊNCIA",
        canonical: "TREND",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "TERAZ",
        canonical: "NOW",
        languages: &["pl"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "TERÜLET",
        canonical: "AREAS",
        languages: &["hu"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "TEST.CHI",
        canonical: "CHITEST",
        languages: &["it", "pl"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "TEST.CHI.QUAD",
        canonical: "CHISQ.TEST",
        languages: &["it"],
    },
    // MS: excel/functions/ftest-function
    LocalizedFunctionAlias {
        localized: "TEST.F",
        canonical: "FTEST",
        languages: &["fr", "it", "pl"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "TEST.KHIDEUX",
        canonical: "CHITEST",
        languages: &["fr"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "TEST.STUDENT",
        canonical: "TTEST",
        languages: &["fr"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "TEST.T",
        canonical: "TTEST",
        languages: &["it", "pl"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "TEST.Z",
        canonical: "ZTEST",
        languages: &["fr", "it", "pl"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "TESTE.CHI",
        canonical: "CHITEST",
        languages: &["pt"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "TESTE.CHIQ",
        canonical: "CHISQ.TEST",
        languages: &["pt"],
    },
    // MS: excel/functions/f-test-function
    LocalizedFunctionAlias {
        localized: "TESTE.F",
        canonical: "F.TEST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "TESTE.QUI",
        canonical: "CHITEST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "TESTE.QUIQUA",
        canonical: "CHISQ.TEST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/t-test-function
    LocalizedFunctionAlias {
        localized: "TESTE.T",
        canonical: "T.TEST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/z-test-function
    LocalizedFunctionAlias {
        localized: "TESTE.Z",
        canonical: "Z.TEST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/ftest-function
    LocalizedFunctionAlias {
        localized: "TESTEF",
        canonical: "FTEST",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "TESTET",
        canonical: "TTEST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "TESTEZ",
        canonical: "ZTEST",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/f-test-function
    LocalizedFunctionAlias {
        localized: "TESTF",
        canonical: "F.TEST",
        languages: &["it"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "TESTO",
        canonical: "TEXT",
        languages: &["it"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "TESTO.DOPO",
        canonical: "TEXTAFTER",
        languages: &["it"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "TESTO.FORMULA",
        canonical: "FORMULATEXT",
        languages: &["it"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "TESTO.PRIMA",
        canonical: "TEXTBEFORE",
        languages: &["it"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "TESTO.UNISCI",
        canonical: "TEXTJOIN",
        languages: &["it"],
    },
    // MS: excel/functions/t-test-function
    LocalizedFunctionAlias {
        localized: "TESTT",
        canonical: "T.TEST",
        languages: &["it"],
    },
    // MS: excel/functions/z-test-function
    LocalizedFunctionAlias {
        localized: "TESTZ",
        canonical: "Z.TEST",
        languages: &["it"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "TETO",
        canonical: "CEILING",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "TETO.MAT",
        canonical: "CEILING.MATH",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "TETO.PRECISO",
        canonical: "CEILING.PRECISE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "TEXTE",
        canonical: "TEXT",
        languages: &["fr"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "TEXTE.APRES",
        canonical: "TEXTAFTER",
        languages: &["fr"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "TEXTEFTER",
        canonical: "TEXTAFTER",
        languages: &["sv"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "TEXTKETTE",
        canonical: "CONCAT",
        languages: &["de"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "TEXTNUM",
        canonical: "VALUE",
        languages: &["sv"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "TEXTO",
        canonical: "TEXT",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "TEXTO.BAHT",
        canonical: "BAHTTEXT",
        languages: &["pt"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "TEXTOANTES",
        canonical: "TEXTBEFORE",
        languages: &["pt"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "TEXTOBAHT",
        canonical: "BAHTTEXT",
        languages: &["es"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "TEXTODEPOIS",
        canonical: "TEXTAFTER",
        languages: &["pt"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "TEXTPŘED",
        canonical: "TEXTBEFORE",
        languages: &["cs"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "TEXTZA",
        canonical: "TEXTAFTER",
        languages: &["cs"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "TFORDELING",
        canonical: "TDIST",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/tan-function
    LocalizedFunctionAlias {
        localized: "TG",
        canonical: "TAN",
        languages: &["cs"],
    },
    // MS: excel/functions/tanh-function
    LocalizedFunctionAlias {
        localized: "TGH",
        canonical: "TANH",
        languages: &["cs"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "TID",
        canonical: "TIME",
        languages: &["nb"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "TIDSVERDI",
        canonical: "TIMEVALUE",
        languages: &["nb"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "TIDSVÆRDI",
        canonical: "TIMEVALUE",
        languages: &["da"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "TIDVÄRDE",
        canonical: "TIMEVALUE",
        languages: &["sv"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "TIJD",
        canonical: "TIME",
        languages: &["nl"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "TIJDWAARDE",
        canonical: "TIMEVALUE",
        languages: &["nl"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "TILFELDIG",
        canonical: "RAND",
        languages: &["nb"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "TILFELDIGMELLOM",
        canonical: "RANDBETWEEN",
        languages: &["nb"],
    },
    // MS: excel/functions/torow-function
    LocalizedFunctionAlias {
        localized: "TILLRAD",
        canonical: "TOROW",
        languages: &["sv"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "TIMME",
        canonical: "HOUR",
        languages: &["sv"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "TIPO",
        canonical: "TYPE",
        languages: &["es", "it", "pt", "pt-BR"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "TIPO.DE.ERROR",
        canonical: "ERROR.TYPE",
        languages: &["es"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "TIPO.ERRO",
        canonical: "ERROR.TYPE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "TIR",
        canonical: "IRR",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "TIR.COST",
        canonical: "IRR",
        languages: &["it"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "TIR.NO.PER",
        canonical: "XIRR",
        languages: &["es"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "TIR.VAR",
        canonical: "MIRR",
        languages: &["it"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "TIR.X",
        canonical: "XIRR",
        languages: &["it"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "TIRAR",
        canonical: "CLEAN",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "TIRM",
        canonical: "MIRR",
        languages: &["es"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "TISZTÍT",
        canonical: "CLEAN",
        languages: &["hu"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "TIZEDES",
        canonical: "DECIMAL",
        languages: &["hu"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "TJAKAUMA",
        canonical: "TDIST",
        languages: &["fi"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "TJAKAUMA.KÄÄNT",
        canonical: "TINV",
        languages: &["fi"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "TKESKIARVO",
        canonical: "DAVERAGE",
        languages: &["fi"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "TKESKIHAJONTA",
        canonical: "DSTDEV",
        languages: &["fi"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "TKESKIHAJONTAP",
        canonical: "DSTDEVP",
        languages: &["fi"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "TLASKE",
        canonical: "DCOUNT",
        languages: &["fi"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "TLASKEA",
        canonical: "DCOUNTA",
        languages: &["fi"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "TMAKS",
        canonical: "DMAX",
        languages: &["fi"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "TMIN",
        canonical: "DMIN",
        languages: &["fi"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "TNOUDA",
        canonical: "DGET",
        languages: &["fi"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "TNÉV",
        canonical: "PROPER",
        languages: &["hu"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "TODENNÄKÖISYYS",
        canonical: "PROB",
        languages: &["fi"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "TOEK.WAARDE2",
        canonical: "FVSCHEDULE",
        languages: &["nl"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "TOISTA",
        canonical: "REPT",
        languages: &["fi"],
    },
    // MS: excel/functions/take-function
    LocalizedFunctionAlias {
        localized: "TOMAR",
        canonical: "TAKE",
        languages: &["es"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "TOPANAPARA",
        canonical: "CUMPRINC",
        languages: &["tr"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "TOPKARE",
        canonical: "SUMSQ",
        languages: &["tr"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "TOPLA",
        canonical: "SUM",
        languages: &["tr"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "TOPLA.ÇARPIM",
        canonical: "SUMPRODUCT",
        languages: &["tr"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "TOPLAMA",
        canonical: "AGGREGATE",
        languages: &["tr"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "TOPPIGHET",
        canonical: "KURT",
        languages: &["sv"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "TOPSTEJL",
        canonical: "KURT",
        languages: &["da"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "TOPX2AY2",
        canonical: "SUMX2PY2",
        languages: &["tr"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "TOPX2EY2",
        canonical: "SUMX2MY2",
        languages: &["tr"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "TOPXEY2",
        canonical: "SUMXMY2",
        languages: &["tr"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "TOPÖDENENFAİZ",
        canonical: "CUMIPMT",
        languages: &["tr"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "TOSI",
        canonical: "TRUE",
        languages: &["fi"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "TOT.ROI",
        canonical: "RRI",
        languages: &["fi"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSPONER",
        canonical: "TRANSPOSE",
        languages: &["da", "es", "nb"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSPONERA",
        canonical: "TRANSPOSE",
        languages: &["sv"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSPONEREN",
        canonical: "TRANSPOSE",
        languages: &["nl"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSPONOI",
        canonical: "TRANSPOSE",
        languages: &["fi"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSPONUJ",
        canonical: "TRANSPOSE",
        languages: &["pl"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSPOR",
        canonical: "TRANSPOSE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSPOZICE",
        canonical: "TRANSPOSE",
        languages: &["cs"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "TRANSZPONÁLÁS",
        canonical: "TRANSPOSE",
        languages: &["hu"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "TRI",
        canonical: "IRR",
        languages: &["fr"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "TRI.PAIEMENTS",
        canonical: "XIRR",
        languages: &["fr"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "TRIMME",
        canonical: "TRIM",
        languages: &["nb"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "TRIMMEDEL",
        canonical: "TRIMMEAN",
        languages: &["sv"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "TRIMMET.GJENNOMSNITT",
        canonical: "TRIMMEAN",
        languages: &["nb"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "TRIMMIDDELVÆRDI",
        canonical: "TRIMMEAN",
        languages: &["da"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "TRONCA",
        canonical: "TRUNC",
        languages: &["it"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "TRONQUE",
        canonical: "TRUNC",
        languages: &["fr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "TROUVE",
        canonical: "FIND",
        languages: &["fr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "TROUVERB",
        canonical: "FINDB",
        languages: &["fr"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "TROVA",
        canonical: "FIND",
        languages: &["it"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "TROVA.B",
        canonical: "FINDB",
        languages: &["it"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "TRUNCAR",
        canonical: "TRUNC",
        languages: &["es", "pt"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "TSUMMA",
        canonical: "DSUM",
        languages: &["fi"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "TTERS",
        canonical: "TINV",
        languages: &["tr"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "TTESTI",
        canonical: "TTEST",
        languages: &["fi"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "TTULO",
        canonical: "DPRODUCT",
        languages: &["fi"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "TULEVA.ARVO",
        canonical: "FV",
        languages: &["fi"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "TULEVA.ARVO.ERIKORKO",
        canonical: "FVSCHEDULE",
        languages: &["fi"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "TULO",
        canonical: "PRODUCT",
        languages: &["fi"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "TULOJEN.SUMMA",
        canonical: "SUMPRODUCT",
        languages: &["fi"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "TUNNIT",
        canonical: "HOUR",
        languages: &["fi"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "TUOTTO",
        canonical: "YIELD",
        languages: &["fi"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "TUOTTO.DISK",
        canonical: "YIELDDISC",
        languages: &["fi"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "TUOTTO.ERÄP",
        canonical: "YIELDMAT",
        languages: &["fi"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "TVARIANSSI",
        canonical: "DVAR",
        languages: &["fi"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "TVARIANSSIP",
        canonical: "DVARP",
        languages: &["fi"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "TVERT",
        canonical: "TDIST",
        languages: &["de"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "TW",
        canonical: "FV",
        languages: &["nl"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "TYP",
        canonical: "TYPE",
        languages: &["cs", "de", "pl"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "TYPE.ERREUR",
        canonical: "ERROR.TYPE",
        languages: &["fr"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "TYPE.FOUT",
        canonical: "ERROR.TYPE",
        languages: &["nl"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "TYPVÄRDE.ETT",
        canonical: "MODE.SNGL",
        languages: &["sv"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "TYPVÄRDE.FLERA",
        canonical: "MODE.MULT",
        languages: &["sv"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "TYYPPI",
        canonical: "TYPE",
        languages: &["fi"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "TYÖPÄIVÄ",
        canonical: "WORKDAY",
        languages: &["fi"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "TYÖPÄIVÄ.KANSVÄL",
        canonical: "WORKDAY.INTL",
        languages: &["fi"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "TYÖPÄIVÄT",
        canonical: "NETWORKDAYS",
        languages: &["fi"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "TYÖPÄIVÄT.KANSVÄL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["fi"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "TÄMÄ.PÄIVÄ",
        canonical: "TODAY",
        languages: &["fi"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "TÆL",
        canonical: "COUNT",
        languages: &["da"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "TÆL.HVISER",
        canonical: "COUNTIFS",
        languages: &["da"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "TÆLV",
        canonical: "COUNTA",
        languages: &["da"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "TÉNYLEGES",
        canonical: "EFFECT",
        languages: &["hu"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "TÍPUS",
        canonical: "TYPE",
        languages: &["hu"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "TÖBBSZ.KEREKÍT",
        canonical: "MROUND",
        languages: &["hu"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "TÖMB.SZÖVEGGÉ",
        canonical: "ARRAYTOTEXT",
        languages: &["hu"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "TÖRTÉV",
        canonical: "YEARFRAC",
        languages: &["hu"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "TÜMHATAİŞLEV",
        canonical: "ERFC",
        languages: &["tr"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "TÜMHATAİŞLEV.DUYARLI",
        canonical: "ERFC.PRECISE",
        languages: &["tr"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "TÜR",
        canonical: "TYPE",
        languages: &["tr"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "UDDAFAVKASTNING",
        canonical: "ODDFYIELD",
        languages: &["sv"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "UDDAFPRIS",
        canonical: "ODDFPRICE",
        languages: &["sv"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "UDDASAVKASTNING",
        canonical: "ODDLYIELD",
        languages: &["sv"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "UDDASPRIS",
        canonical: "ODDLPRICE",
        languages: &["sv"],
    },
    // MS: excel/functions/drop-function
    LocalizedFunctionAlias {
        localized: "UDELAD",
        canonical: "DROP",
        languages: &["da"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "UDVID",
        canonical: "EXPAND",
        languages: &["da"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "UFNOŚĆ",
        canonical: "CONFIDENCE",
        languages: &["pl"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "UFNOŚĆ.NORM",
        canonical: "CONFIDENCE.NORM",
        languages: &["pl"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "UFNOŚĆ.T",
        canonical: "CONFIDENCE.T",
        languages: &["pl"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "UGE.NR",
        canonical: "WEEKNUM",
        languages: &["da"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "UGEDAG",
        canonical: "WEEKDAY",
        languages: &["da"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "UITBREIDEN",
        canonical: "EXPAND",
        languages: &["nl"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "UKEDAG",
        canonical: "WEEKDAY",
        languages: &["nb"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "UKENR",
        canonical: "WEEKNUM",
        languages: &["nb"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "ULIGE",
        canonical: "ODD",
        languages: &["da"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "ULIGE.FØRSTE.AFKAST",
        canonical: "ODDFYIELD",
        languages: &["da"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "ULIGE.KURS.PÅLYDENDE",
        canonical: "ODDFPRICE",
        languages: &["da"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "ULIGE.SIDSTE.AFKAST",
        canonical: "ODDLYIELD",
        languages: &["da"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "ULIGE.SIDSTE.KURS",
        canonical: "ODDLPRICE",
        languages: &["da"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "UMWANDELN",
        canonical: "CONVERT",
        languages: &["de"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "UND",
        canonical: "AND",
        languages: &["de"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "UNGERADE",
        canonical: "ODD",
        languages: &["de"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNICAR",
        canonical: "UNICHAR",
        languages: &["es", "fr", "pt"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNICODEKARAKTERİ",
        canonical: "UNICHAR",
        languages: &["tr"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNICODEMERKKI",
        canonical: "UNICHAR",
        languages: &["fi"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNICODETEGN",
        canonical: "UNICHAR",
        languages: &["nb"],
    },
    // MS: excel/functions/unique-function
    LocalizedFunctionAlias {
        localized: "UNICOS",
        canonical: "UNIQUE",
        languages: &["es"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "UNIDM",
        canonical: "MUNIT",
        languages: &["pt"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNIKARAKTER",
        canonical: "UNICHAR",
        languages: &["hu"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "UNIRCADENAS",
        canonical: "TEXTJOIN",
        languages: &["es"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "UNIRTEXTO",
        canonical: "TEXTJOIN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNITECKENKOD",
        canonical: "UNICHAR",
        languages: &["sv"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNITEKEN",
        canonical: "UNICHAR",
        languages: &["nl"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "UNIZEICHEN",
        canonical: "UNICHAR",
        languages: &["de"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "UNREGER.REND",
        canonical: "ODDFYIELD",
        languages: &["de"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "UNREGLE.KURS",
        canonical: "ODDLPRICE",
        languages: &["de"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "UNREGLE.REND",
        canonical: "ODDLYIELD",
        languages: &["de"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "UNTERGRENZE",
        canonical: "FLOOR",
        languages: &["de"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "UNTERGRENZE.GENAU",
        canonical: "FLOOR.PRECISE",
        languages: &["de"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "UNTERGRENZE.MATHEMATIK",
        canonical: "FLOOR.MATH",
        languages: &["de"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "UPPHÖJT.TILL",
        canonical: "POWER",
        languages: &["sv"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "UPPLOBLRÄNTA",
        canonical: "ACCRINTM",
        languages: &["sv"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "UPPLRÄNTA",
        canonical: "ACCRINT",
        languages: &["sv"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "URL.CODEREN",
        canonical: "ENCODEURL",
        languages: &["nl"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "URL.KODE",
        canonical: "ENCODEURL",
        languages: &["nb"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "URL.KÓDOL",
        canonical: "ENCODEURL",
        languages: &["hu"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "URLCODIEREN",
        canonical: "ENCODEURL",
        languages: &["de"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "URLKODLA",
        canonical: "ENCODEURL",
        languages: &["tr"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "URLKOODAUS",
        canonical: "ENCODEURL",
        languages: &["fi"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "USANN",
        canonical: "FALSE",
        languages: &["nb"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "USEKNOUT",
        canonical: "TRUNC",
        languages: &["cs"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "USUŃ.ZBĘDNE.ODSTĘPY",
        canonical: "TRIM",
        languages: &["pl"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "USZEREGOWANY.ELEMENT.MODUŁU",
        canonical: "CUBERANKEDMEMBER",
        languages: &["pl"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "UTOLSÓ.SZELVÉNYDÁTUM",
        canonical: "COUPPCD",
        languages: &["hu"],
    },
    // MS: excel/functions/expand-function
    LocalizedFunctionAlias {
        localized: "UTVID",
        canonical: "EXPAND",
        languages: &["nb"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "UUR",
        canonical: "HOUR",
        languages: &["nl"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "UZUNLUK",
        canonical: "LEN",
        languages: &["tr"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "UZUNLUKB",
        canonical: "LENB",
        languages: &["tr"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "VA",
        canonical: "PV",
        languages: &["es", "fr", "it", "pt"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "VAGY",
        canonical: "OR",
        languages: &["hu"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "VAIHDA",
        canonical: "SUBSTITUTE",
        languages: &["fi"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "VAIHDA",
        canonical: "SWITCH",
        languages: &["fi"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "VAL",
        canonical: "DGET",
        languages: &["tr"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "VAL",
        canonical: "NPV",
        languages: &["pt"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "VAL.DISPARI",
        canonical: "ISODD",
        languages: &["it"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "VAL.FORMULA",
        canonical: "ISFORMULA",
        languages: &["it"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "VAL.FUT",
        canonical: "FV",
        languages: &["it"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "VAL.FUT.CAPITALE",
        canonical: "FVSCHEDULE",
        languages: &["it"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "VAL.PARI",
        canonical: "ISEVEN",
        languages: &["it"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "VALEUR.ENCAISSEMENT",
        canonical: "PRICEDISC",
        languages: &["fr"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "VALEUR.NOMINALE",
        canonical: "RECEIVED",
        languages: &["fr"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "VALEURCUBE",
        canonical: "CUBEVALUE",
        languages: &["fr"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "VALEURNOMBRE",
        canonical: "NUMBERVALUE",
        languages: &["fr"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "VALITSE.INDEKSI",
        canonical: "CHOOSE",
        languages: &["fi"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "VALOR",
        canonical: "VALUE",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "VALOR.NUMERO",
        canonical: "NUMBERVALUE",
        languages: &["es"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "VALOR.NÚMERO",
        canonical: "NUMBERVALUE",
        languages: &["pt"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "VALOR.TEMPO",
        canonical: "TIMEVALUE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "VALORATEXTO",
        canonical: "VALUETOTEXT",
        languages: &["es"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "VALORCUBO",
        canonical: "CUBEVALUE",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "VALORE",
        canonical: "VALUE",
        languages: &["it"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "VALORE.CUBO",
        canonical: "CUBEVALUE",
        languages: &["it"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "VALORNUMÉRICO",
        canonical: "NUMBERVALUE",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "VALORPARATEXTO",
        canonical: "VALUETOTEXT",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "VALUTA",
        canonical: "DOLLAR",
        languages: &["it", "nb"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "VALUTA.DEC",
        canonical: "DOLLARDE",
        languages: &["it"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "VALUTA.FRAZ",
        canonical: "DOLLARFR",
        languages: &["it"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "VALUUTTA",
        canonical: "DOLLAR",
        languages: &["fi"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "VALUUTTA.DES",
        canonical: "DOLLARDE",
        languages: &["fi"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "VALUUTTA.MURTO",
        canonical: "DOLLARFR",
        languages: &["fi"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "VALÓSZÍNŰSÉG",
        canonical: "PROB",
        languages: &["hu"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "VAN",
        canonical: "NPV",
        languages: &["fr", "it"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "VAN.PAIEMENTS",
        canonical: "XNPV",
        languages: &["fr"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "VAN.X",
        canonical: "XNPV",
        languages: &["it"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "VANDAAG",
        canonical: "TODAY",
        languages: &["nl"],
    },
    // MS: excel/functions/var-s-function
    LocalizedFunctionAlias {
        localized: "VAR.A",
        canonical: "VAR.S",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/var-s-function
    LocalizedFunctionAlias {
        localized: "VAR.C",
        canonical: "VAR.S",
        languages: &["it"],
    },
    // MS: excel/functions/var-s-function
    LocalizedFunctionAlias {
        localized: "VAR.M",
        canonical: "VAR.S",
        languages: &["hu"],
    },
    // MS: excel/functions/varp-function
    LocalizedFunctionAlias {
        localized: "VAR.POP",
        canonical: "VARP",
        languages: &["it"],
    },
    // MS: excel/functions/varpa-function
    LocalizedFunctionAlias {
        localized: "VAR.POP.VALORI",
        canonical: "VARPA",
        languages: &["it"],
    },
    // MS: excel/functions/vara-function
    LocalizedFunctionAlias {
        localized: "VAR.VALORI",
        canonical: "VARA",
        languages: &["it"],
    },
    // MS: excel/functions/var-function
    LocalizedFunctionAlias {
        localized: "VAR.VÝBĚR",
        canonical: "VAR",
        languages: &["cs"],
    },
    // MS: excel/functions/var-function
    LocalizedFunctionAlias {
        localized: "VAREST",
        canonical: "VAR",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/var-function
    LocalizedFunctionAlias {
        localized: "VARIANS",
        canonical: "VAR",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/var-p-function
    LocalizedFunctionAlias {
        localized: "VARIANS.P",
        canonical: "VAR.P",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/var-s-function
    LocalizedFunctionAlias {
        localized: "VARIANS.S",
        canonical: "VAR.S",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/vara-function
    LocalizedFunctionAlias {
        localized: "VARIANSA",
        canonical: "VARA",
        languages: &["nb"],
    },
    // MS: excel/functions/varp-function
    LocalizedFunctionAlias {
        localized: "VARIANSP",
        canonical: "VARP",
        languages: &["da", "nb"],
    },
    // MS: excel/functions/varpa-function
    LocalizedFunctionAlias {
        localized: "VARIANSPA",
        canonical: "VARPA",
        languages: &["nb"],
    },
    // MS: excel/functions/varpa-function
    LocalizedFunctionAlias {
        localized: "VARIANSPV",
        canonical: "VARPA",
        languages: &["da"],
    },
    // MS: excel/functions/vara-function
    LocalizedFunctionAlias {
        localized: "VARIANSV",
        canonical: "VARA",
        languages: &["da"],
    },
    // MS: excel/functions/var-function
    LocalizedFunctionAlias {
        localized: "VARIANZ",
        canonical: "VAR",
        languages: &["de"],
    },
    // MS: excel/functions/vara-function
    LocalizedFunctionAlias {
        localized: "VARIANZA",
        canonical: "VARA",
        languages: &["de"],
    },
    // MS: excel/functions/varp-function
    LocalizedFunctionAlias {
        localized: "VARIANZEN",
        canonical: "VARP",
        languages: &["de"],
    },
    // MS: excel/functions/varpa-function
    LocalizedFunctionAlias {
        localized: "VARIANZENA",
        canonical: "VARPA",
        languages: &["de"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "VARIATION",
        canonical: "GROWTH",
        languages: &["de"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "VARIATIONEN",
        canonical: "PERMUT",
        languages: &["de"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "VARIATIONEN2",
        canonical: "PERMUTATIONA",
        languages: &["de"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "VARIGHED",
        canonical: "DURATION",
        languages: &["da"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "VARIGHET",
        canonical: "DURATION",
        languages: &["nb"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "VARIÁCIÓK",
        canonical: "PERMUT",
        languages: &["hu"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "VARIÁCIÓK.ISM",
        canonical: "PERMUTATIONA",
        languages: &["hu"],
    },
    // MS: excel/functions/varp-function
    LocalizedFunctionAlias {
        localized: "VARS",
        canonical: "VARP",
        languages: &["tr"],
    },
    // MS: excel/functions/varpa-function
    LocalizedFunctionAlias {
        localized: "VARSA",
        canonical: "VARPA",
        languages: &["tr"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "VASEN",
        canonical: "LEFT",
        languages: &["fi"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "VASENB",
        canonical: "LEFTB",
        languages: &["fi"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "VAST",
        canonical: "FIXED",
        languages: &["nl"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "VASTINE",
        canonical: "MATCH",
        languages: &["fi"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "VC",
        canonical: "FV",
        languages: &["fr"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "VC.PAIEMENTS",
        canonical: "FVSCHEDULE",
        languages: &["fr"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "VDEGRAVSKR",
        canonical: "VDB",
        languages: &["sv"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "VE",
        canonical: "AND",
        languages: &["tr"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "VECKODAG",
        canonical: "WEEKDAY",
        languages: &["sv"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "VECKONR",
        canonical: "WEEKNUM",
        languages: &["sv"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "VEKST",
        canonical: "GROWTH",
        languages: &["nb"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "VELG",
        canonical: "CHOOSE",
        languages: &["nb"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "VELKÁ",
        canonical: "UPPER",
        languages: &["cs"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "VELKÁ2",
        canonical: "PROPER",
        languages: &["cs"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "VENSTRE",
        canonical: "LEFT",
        languages: &["da"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "VENSTREB",
        canonical: "LEFTB",
        languages: &["da"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "VERDADEIRO",
        canonical: "TRUE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "VERDADERO",
        canonical: "TRUE",
        languages: &["es"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "VERDI",
        canonical: "VALUE",
        languages: &["nb"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "VERDIAVS",
        canonical: "VDB",
        languages: &["nb"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "VERDITILTEKST",
        canonical: "VALUETOTEXT",
        languages: &["nb"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "VERDITYPE",
        canonical: "TYPE",
        languages: &["nb"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "VERGELIJKEN",
        canonical: "MATCH",
        languages: &["nl"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "VERGLEICH",
        canonical: "MATCH",
        languages: &["de"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "VERKETTEN",
        canonical: "CONCATENATE",
        languages: &["de"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "VERKKOPALVELU",
        canonical: "WEBSERVICE",
        languages: &["fi"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "VERO",
        canonical: "TRUE",
        languages: &["it"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "VERSALER",
        canonical: "UPPER",
        languages: &["sv"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "VERSCHUIVING",
        canonical: "OFFSET",
        languages: &["nl"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "VERT.STAPELEN",
        canonical: "VSTACK",
        languages: &["nl"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "VERT.ZOEKEN",
        canonical: "VLOOKUP",
        languages: &["nl"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "VERTAA",
        canonical: "EXACT",
        languages: &["fi"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "VERVANGEN",
        canonical: "REPLACE",
        languages: &["nl"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "VERVANGENB",
        canonical: "REPLACEB",
        languages: &["nl"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "VERWEIS",
        canonical: "LOOKUP",
        languages: &["de"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "VF",
        canonical: "FV",
        languages: &["es", "pt", "pt-BR"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "VF.PLAN",
        canonical: "FVSCHEDULE",
        languages: &["es"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "VFPLANO",
        canonical: "FVSCHEDULE",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "VHAKU",
        canonical: "HLOOKUP",
        languages: &["fi"],
    },
    // MS: excel/functions/rtd-function
    LocalizedFunctionAlias {
        localized: "VIA",
        canonical: "RTD",
        languages: &["hu"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "VIIKKO.ISO.NRO",
        canonical: "ISOWEEKNUM",
        languages: &["fi"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "VIIKKO.NRO",
        canonical: "WEEKNUM",
        languages: &["fi"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "VIIKONPÄIVÄ",
        canonical: "WEEKDAY",
        languages: &["fi"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "VIND",
        canonical: "FIND",
        languages: &["nl"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "VIND.ALLES.B",
        canonical: "FINDB",
        languages: &["nl"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "VIND.SPEC",
        canonical: "SEARCH",
        languages: &["nl"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "VIND.SPEC.B",
        canonical: "SEARCHB",
        languages: &["nl"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "VIRHEEN.LAJI",
        canonical: "ERROR.TYPE",
        languages: &["fi"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "VIRHEFUNKTIO",
        canonical: "ERF",
        languages: &["fi"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "VIRHEFUNKTIO.KOMPLEMENTTI",
        canonical: "ERFC",
        languages: &["fi"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "VIRHEFUNKTIO.KOMPLEMENTTI.TARKKA",
        canonical: "ERFC.PRECISE",
        languages: &["fi"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "VIRHEFUNKTIO.TARKKA",
        canonical: "ERF.PRECISE",
        languages: &["fi"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "VKERES",
        canonical: "HLOOKUP",
        languages: &["hu"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "VNA",
        canonical: "NPV",
        languages: &["es"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "VNA.NO.PER",
        canonical: "XNPV",
        languages: &["es"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "VOPSLAG",
        canonical: "HLOOKUP",
        languages: &["da"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "VORZEICHEN",
        canonical: "SIGN",
        languages: &["de"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "VP",
        canonical: "PV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "VPINO",
        canonical: "VSTACK",
        languages: &["fi"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "VPL",
        canonical: "NPV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "VPM",
        canonical: "PMT",
        languages: &["fr"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "VRAI",
        canonical: "TRUE",
        languages: &["fr"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "VRUNDEN",
        canonical: "MROUND",
        languages: &["de"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "VSA",
        canonical: "VDB",
        languages: &["da"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "VSEÇMAK",
        canonical: "DMAX",
        languages: &["tr"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "VSEÇMİN",
        canonical: "DMIN",
        languages: &["tr"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "VSEÇORT",
        canonical: "DAVERAGE",
        languages: &["tr"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "VSEÇSAY",
        canonical: "DCOUNT",
        languages: &["tr"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "VSEÇSAYDOLU",
        canonical: "DCOUNTA",
        languages: &["tr"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "VSEÇSTDSAPMA",
        canonical: "DSTDEV",
        languages: &["tr"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "VSEÇSTDSAPMAS",
        canonical: "DSTDEVP",
        languages: &["tr"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "VSEÇTOPLA",
        canonical: "DSUM",
        languages: &["tr"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "VSEÇVAR",
        canonical: "DVAR",
        languages: &["tr"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "VSEÇVARS",
        canonical: "DVARP",
        languages: &["tr"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "VSEÇÇARP",
        canonical: "DPRODUCT",
        languages: &["tr"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "VSTAK",
        canonical: "VSTACK",
        languages: &["da"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "VSTAKK",
        canonical: "VSTACK",
        languages: &["nb"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "VSTAPELN",
        canonical: "VSTACK",
        languages: &["de"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "VUOSI",
        canonical: "YEAR",
        languages: &["fi"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "VUOSI.OSA",
        canonical: "YEARFRAC",
        languages: &["fi"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "VUOSIPOISTO",
        canonical: "SYD",
        languages: &["fi"],
    },
    // MS: excel/functions/chooserows-function
    LocalizedFunctionAlias {
        localized: "VYBERŘÁDKY",
        canonical: "CHOOSEROWS",
        languages: &["cs"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "VYHLEDAT",
        canonical: "LOOKUP",
        languages: &["cs"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "VYČISTIT",
        canonical: "CLEAN",
        languages: &["cs"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "VÁLASZT",
        canonical: "CHOOSE",
        languages: &["hu"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "VÄLISUMMA",
        canonical: "SUBTOTAL",
        languages: &["fi"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "VÄLJ",
        canonical: "CHOOSE",
        languages: &["sv"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "VÄNSTER",
        canonical: "LEFT",
        languages: &["sv"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "VÄNSTERB",
        canonical: "LEFTB",
        languages: &["sv"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "VÄRDETILLTEXT",
        canonical: "VALUETOTEXT",
        languages: &["sv"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "VÄXLA",
        canonical: "SWITCH",
        languages: &["sv"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "VÆLG",
        canonical: "CHOOSE",
        languages: &["da"],
    },
    // MS: excel/functions/choosecols-function
    LocalizedFunctionAlias {
        localized: "VÆLGKOL",
        canonical: "CHOOSECOLS",
        languages: &["da"],
    },
    // MS: excel/functions/chooserows-function
    LocalizedFunctionAlias {
        localized: "VÆLGRÆKKER",
        canonical: "CHOOSEROWS",
        languages: &["da"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "VÆRDITILTEKST",
        canonical: "VALUETOTEXT",
        languages: &["da"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "VÆRDITYPE",
        canonical: "TYPE",
        languages: &["da"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "VÉL",
        canonical: "RAND",
        languages: &["hu"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "VÉLETLEN.KÖZÖTT",
        canonical: "RANDBETWEEN",
        languages: &["hu"],
    },
    // MS: excel/functions/randarray-function
    LocalizedFunctionAlias {
        localized: "VÉLETLENTÖMB",
        canonical: "RANDARRAY",
        languages: &["hu"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "VÍZSZ.HALMOZÁS",
        canonical: "HSTACK",
        languages: &["hu"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "WAAR",
        canonical: "TRUE",
        languages: &["nl"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "WAARDE",
        canonical: "VALUE",
        languages: &["nl"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "WAHL",
        canonical: "CHOOSE",
        languages: &["de"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "WAHR",
        canonical: "TRUE",
        languages: &["de"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "WAHRSCHBEREICH",
        canonical: "PROB",
        languages: &["de"],
    },
    // MS: excel/functions/var-function
    LocalizedFunctionAlias {
        localized: "WARIANCJA",
        canonical: "VAR",
        languages: &["pl"],
    },
    // MS: excel/functions/vara-function
    LocalizedFunctionAlias {
        localized: "WARIANCJA.A",
        canonical: "VARA",
        languages: &["pl"],
    },
    // MS: excel/functions/var-p-function
    LocalizedFunctionAlias {
        localized: "WARIANCJA.POP",
        canonical: "VAR.P",
        languages: &["pl"],
    },
    // MS: excel/functions/varp-function
    LocalizedFunctionAlias {
        localized: "WARIANCJA.POPUL",
        canonical: "VARP",
        languages: &["pl"],
    },
    // MS: excel/functions/varpa-function
    LocalizedFunctionAlias {
        localized: "WARIANCJA.POPUL.A",
        canonical: "VARPA",
        languages: &["pl"],
    },
    // MS: excel/functions/var-s-function
    LocalizedFunctionAlias {
        localized: "WARIANCJA.PRÓBKI",
        canonical: "VAR.S",
        languages: &["pl"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "WART.PRZYSZŁ.KAP",
        canonical: "FVSCHEDULE",
        languages: &["pl"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "WARTOŚĆ",
        canonical: "VALUE",
        languages: &["pl"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "WARTOŚĆ.LICZBOWA",
        canonical: "NUMBERVALUE",
        languages: &["pl"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "WARTOŚĆ.MODUŁU",
        canonical: "CUBEVALUE",
        languages: &["pl"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "WARTOŚĆ.NA.TEKST",
        canonical: "VALUETOTEXT",
        languages: &["pl"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "WARUNKI",
        canonical: "IFS",
        languages: &["pl"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "WEBBTJÄNST",
        canonical: "WEBSERVICE",
        languages: &["sv"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "WEBDIENST",
        canonical: "WEBSERVICE",
        languages: &["de"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "WEBHİZMETİ",
        canonical: "WEBSERVICE",
        languages: &["tr"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "WEBSZOLGÁLTATÁS",
        canonical: "WEBSERVICE",
        languages: &["hu"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "WEBTJENESTE",
        canonical: "WEBSERVICE",
        languages: &["da"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "WECHSELN",
        canonical: "SUBSTITUTE",
        languages: &["de"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "WEEKDAG",
        canonical: "WEEKDAY",
        languages: &["nl"],
    },
    // MS: excel/functions/drop-function
    LocalizedFunctionAlias {
        localized: "WEGLATEN",
        canonical: "DROP",
        languages: &["nl"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.DAĞ",
        canonical: "WEIBULL.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.DIST.N",
        canonical: "WEIBULL.DIST",
        languages: &["nb"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.ELOSZLÁS",
        canonical: "WEIBULL.DIST",
        languages: &["hu"],
    },
    // MS: excel/functions/weibull-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.FORDELING",
        canonical: "WEIBULL",
        languages: &["nb"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.FORDELING",
        canonical: "WEIBULL.DIST",
        languages: &["da"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.FÖRD",
        canonical: "WEIBULL.DIST",
        languages: &["sv"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.JAKAUMA",
        canonical: "WEIBULL.DIST",
        languages: &["fi"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.VERD",
        canonical: "WEIBULL.DIST",
        languages: &["nl"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "WEIBULL.VERT",
        canonical: "WEIBULL.DIST",
        languages: &["de"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "WENN",
        canonical: "IF",
        languages: &["de"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "WENNFEHLER",
        canonical: "IFERROR",
        languages: &["de"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "WENNNV",
        canonical: "IFNA",
        languages: &["de"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "WENNS",
        canonical: "IFS",
        languages: &["de"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "WERKDAG",
        canonical: "WORKDAY",
        languages: &["nl"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "WERKDAG.INTL",
        canonical: "WORKDAY.INTL",
        languages: &["nl"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "WERT",
        canonical: "VALUE",
        languages: &["de"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "WEŹDANETABELI",
        canonical: "GETPIVOTDATA",
        languages: &["pl"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "WIEDERHOLEN",
        canonical: "REPT",
        languages: &["de"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "WIELOMIAN",
        canonical: "MULTINOMIAL",
        languages: &["pl"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "WIERSZ",
        canonical: "ROW",
        languages: &["pl"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "WISSEN.CONTROL",
        canonical: "CLEAN",
        languages: &["nl"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "WOCHENTAG",
        canonical: "WEEKDAY",
        languages: &["de"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "WORTEL",
        canonical: "SQRT",
        languages: &["nl"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "WORTEL.PI",
        canonical: "SQRTPI",
        languages: &["nl"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "WSP.KORELACJI",
        canonical: "CORREL",
        languages: &["pl"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "WURZEL",
        canonical: "SQRT",
        languages: &["de"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "WURZELPI",
        canonical: "SQRTPI",
        languages: &["de"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "WVERWEIS",
        canonical: "HLOOKUP",
        languages: &["de"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "WYBIERZ",
        canonical: "CHOOSE",
        languages: &["pl"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "WYPŁ.DATA.NAST",
        canonical: "COUPNCD",
        languages: &["pl"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "WYPŁ.DATA.POPRZ",
        canonical: "COUPPCD",
        languages: &["pl"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "WYPŁ.DNI",
        canonical: "COUPDAYS",
        languages: &["pl"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "WYPŁ.DNI.NAST",
        canonical: "COUPDAYSNC",
        languages: &["pl"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "WYPŁ.DNI.OD.POCZ",
        canonical: "COUPDAYBS",
        languages: &["pl"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "WYPŁ.LICZBA",
        canonical: "COUPNUM",
        languages: &["pl"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "WYST.NAJCZĘŚCIEJ",
        canonical: "MODE",
        languages: &["pl"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "WYST.NAJCZĘŚCIEJ.TABL",
        canonical: "MODE.MULT",
        languages: &["pl"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "WYST.NAJCZĘŚCIEJ.WART",
        canonical: "MODE.SNGL",
        languages: &["pl"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "WYSZUKAJ",
        canonical: "LOOKUP",
        languages: &["pl"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "WYSZUKAJ.PIONOWO",
        canonical: "VLOOKUP",
        languages: &["pl"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "WYSZUKAJ.POZIOMO",
        canonical: "HLOOKUP",
        languages: &["pl"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "WYZNACZNIK.MACIERZY",
        canonical: "MDETERM",
        languages: &["pl"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "WŁAŚCIWOŚĆ.ELEMENTU.MODUŁU",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["pl"],
    },
    // MS: excel/functions/xmatch-function
    LocalizedFunctionAlias {
        localized: "X.DOPASUJPRZYCISK",
        canonical: "XMATCH",
        languages: &["pl"],
    },
    // MS: excel/functions/xlookup-function
    LocalizedFunctionAlias {
        localized: "X.WYSZUKAJ.PRZYCISK",
        canonical: "XLOOKUP",
        languages: &["pl"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "XBMR",
        canonical: "XIRR",
        languages: &["hu"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "XELLER",
        canonical: "XOR",
        languages: &["da", "sv"],
    },
    // MS: excel/functions/xmatch-function
    LocalizedFunctionAlias {
        localized: "XHOL.VAN",
        canonical: "XMATCH",
        languages: &["hu"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "XINTZINSFUSS",
        canonical: "XIRR",
        languages: &["de"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "XIR",
        canonical: "XIRR",
        languages: &["nb"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "XKAPITALWERT",
        canonical: "XNPV",
        languages: &["de"],
    },
    // MS: excel/functions/xlookup-function
    LocalizedFunctionAlias {
        localized: "XKERES",
        canonical: "XLOOKUP",
        languages: &["hu"],
    },
    // MS: excel/functions/xmatch-function
    LocalizedFunctionAlias {
        localized: "XMATCHNINGKNAPP",
        canonical: "XMATCH",
        languages: &["sv"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "XML.FILTEREN",
        canonical: "FILTERXML",
        languages: &["nl"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "XMLFILTERN",
        canonical: "FILTERXML",
        languages: &["de"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "XMLFİLTRELE",
        canonical: "FILTERXML",
        languages: &["tr"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "XMLSZŰRÉS",
        canonical: "FILTERXML",
        languages: &["hu"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "XNJÉ",
        canonical: "XNPV",
        languages: &["hu"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "XNNV",
        canonical: "XNPV",
        languages: &["nb"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "XNUVÄRDE",
        canonical: "XNPV",
        languages: &["sv"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "XO",
        canonical: "XOR",
        languages: &["es"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "XODER",
        canonical: "XOR",
        languages: &["de"],
    },
    // MS: excel/functions/xlookup-function
    LocalizedFunctionAlias {
        localized: "XOPPSLAG",
        canonical: "XLOOKUP",
        languages: &["nb"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "XOU",
        canonical: "XOR",
        languages: &["pt"],
    },
    // MS: excel/functions/xmatch-function
    LocalizedFunctionAlias {
        localized: "XSAMMENLIGN",
        canonical: "XMATCH",
        languages: &["da"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "XTIR",
        canonical: "XIRR",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "XVAGY",
        canonical: "XOR",
        languages: &["hu"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "XVAL",
        canonical: "XNPV",
        languages: &["pt"],
    },
    // MS: excel/functions/xlookup-function
    LocalizedFunctionAlias {
        localized: "XVERWEIS",
        canonical: "XLOOKUP",
        languages: &["de"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "XVPL",
        canonical: "XNPV",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "Y",
        canonical: "AND",
        languages: &["es"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "YADA",
        canonical: "OR",
        languages: &["tr"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "YANLIŞ",
        canonical: "FALSE",
        languages: &["tr"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "YAT",
        canonical: "SYD",
        languages: &["tr"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "YATAYARA",
        canonical: "HLOOKUP",
        languages: &["tr"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "YAZIM.DÜZENİ",
        canonical: "PROPER",
        languages: &["tr"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "YDELSE",
        canonical: "PMT",
        languages: &["da"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "YERİNEKOY",
        canonical: "SUBSTITUTE",
        languages: &["tr"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "YHDISTÄ",
        canonical: "CONCAT",
        languages: &["fi"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "YIL",
        canonical: "YEAR",
        languages: &["tr"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "YILORAN",
        canonical: "YEARFRAC",
        languages: &["tr"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "YKSIKKÖM",
        canonical: "MUNIT",
        languages: &["fi"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "YOKSAY",
        canonical: "NA",
        languages: &["tr"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "YUKARIYUVARLA",
        canonical: "ROUNDUP",
        languages: &["tr"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "YUVARLA",
        canonical: "ROUND",
        languages: &["tr"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "YÜZDEBİRLİK",
        canonical: "PERCENTILE",
        languages: &["tr"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "YÜZDEBİRLİK.DHL",
        canonical: "PERCENTILE.INC",
        languages: &["tr"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "YÜZDEBİRLİK.HRC",
        canonical: "PERCENTILE.EXC",
        languages: &["tr"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "YÜZDERANK",
        canonical: "PERCENTRANK",
        languages: &["tr"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "YÜZDERANK.DHL",
        canonical: "PERCENTRANK.INC",
        languages: &["tr"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "YÜZDERANK.HRC",
        canonical: "PERCENTRANK.EXC",
        languages: &["tr"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "YİNELE",
        canonical: "REPT",
        languages: &["tr"],
    },
    // MS: excel/functions/z-test-function
    LocalizedFunctionAlias {
        localized: "Z.PRÓB",
        canonical: "Z.TEST",
        languages: &["hu"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "Z.PRÓBA",
        canonical: "ZTEST",
        languages: &["hu"],
    },
    // MS: excel/functions/z-test-function
    LocalizedFunctionAlias {
        localized: "Z.TESTI",
        canonical: "Z.TEST",
        languages: &["fi"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "Z.TOETS",
        canonical: "ZTEST",
        languages: &["nl"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "Z.WIELKIEJ.LITERY",
        canonical: "PROPER",
        languages: &["pl"],
    },
    // MS: excel/functions/z-test-function
    LocalizedFunctionAlias {
        localized: "Z.ТЕСТ",
        canonical: "Z.TEST",
        languages: &["ru"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "ZAHLENWERT",
        canonical: "NUMBERVALUE",
        languages: &["de"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "ZAMAN",
        canonical: "TIME",
        languages: &["tr"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "ZAMANSAYISI",
        canonical: "TIMEVALUE",
        languages: &["tr"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "ZAOKR",
        canonical: "ROUND",
        languages: &["pl"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.DO.CAŁK",
        canonical: "INT",
        languages: &["pl"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.DO.NPARZ",
        canonical: "ODD",
        languages: &["pl"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.DO.PARZ",
        canonical: "EVEN",
        languages: &["pl"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.DO.TEKST",
        canonical: "FIXED",
        languages: &["pl"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.DO.WIELOKR",
        canonical: "MROUND",
        languages: &["pl"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.DOLŮ",
        canonical: "FLOOR",
        languages: &["cs"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.DÓŁ",
        canonical: "ROUNDDOWN",
        languages: &["pl"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.GÓRA",
        canonical: "ROUNDUP",
        languages: &["pl"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.NAHORU",
        canonical: "CEILING",
        languages: &["cs"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.W.DÓŁ",
        canonical: "FLOOR",
        languages: &["pl"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.W.DÓŁ.DOKŁ",
        canonical: "FLOOR.PRECISE",
        languages: &["pl"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.W.DÓŁ.MATEMATYCZNE",
        canonical: "FLOOR.MATH",
        languages: &["pl"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.W.GÓRĘ",
        canonical: "CEILING",
        languages: &["pl"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.W.GÓRĘ.DOKŁ",
        canonical: "CEILING.PRECISE",
        languages: &["pl"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "ZAOKR.W.GÓRĘ.MATEMATYCZNE",
        canonical: "CEILING.MATH",
        languages: &["pl"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "ZAOKROUHLIT",
        canonical: "ROUND",
        languages: &["cs"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "ZAOKROUHLIT.NA.LICHÉ",
        canonical: "ODD",
        languages: &["cs"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "ZAOKROUHLIT.NA.SUDÉ",
        canonical: "EVEN",
        languages: &["cs"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "ZAOKROUHLIT.NA.TEXT",
        canonical: "FIXED",
        languages: &["cs"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ZASTĄP",
        canonical: "REPLACE",
        languages: &["pl"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ZASTĄP.B",
        canonical: "REPLACEB",
        languages: &["pl"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "ZEICHEN",
        canonical: "CHAR",
        languages: &["de"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "ZEILE",
        canonical: "ROW",
        languages: &["de"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "ZEILEN",
        canonical: "ROWS",
        languages: &["de"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "ZEIT",
        canonical: "TIME",
        languages: &["de"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "ZEITWERT",
        canonical: "TIMEVALUE",
        languages: &["de"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "ZELFDE.DAG",
        canonical: "EDATE",
        languages: &["nl"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "ZELLE",
        canonical: "CELL",
        languages: &["de"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "ZESTAW.MODUŁÓW",
        canonical: "CUBESET",
        languages: &["pl"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "ZINS",
        canonical: "RATE",
        languages: &["de"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "ZINSSATZ",
        canonical: "INTRATE",
        languages: &["de"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "ZINSTERMNZ",
        canonical: "COUPNCD",
        languages: &["de"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "ZINSTERMTAGE",
        canonical: "COUPDAYS",
        languages: &["de"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "ZINSTERMTAGNZ",
        canonical: "COUPDAYSNC",
        languages: &["de"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "ZINSTERMTAGVA",
        canonical: "COUPDAYBS",
        languages: &["de"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "ZINSTERMVZ",
        canonical: "COUPPCD",
        languages: &["de"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "ZINSTERMZAHL",
        canonical: "COUPNUM",
        languages: &["de"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "ZINSZ",
        canonical: "IPMT",
        languages: &["de"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "ZLEVA",
        canonical: "LEFT",
        languages: &["cs"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "ZNAJDŹ",
        canonical: "FIND",
        languages: &["pl"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "ZNAJDŹB",
        canonical: "FINDB",
        languages: &["pl"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "ZNAK",
        canonical: "CHAR",
        languages: &["cs", "pl"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "ZNAK.LICZBY",
        canonical: "SIGN",
        languages: &["pl"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "ZNAK.UNICODE",
        canonical: "UNICHAR",
        languages: &["pl"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "ZOEKEN",
        canonical: "LOOKUP",
        languages: &["nl"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "ZONES",
        canonical: "AREAS",
        languages: &["fr"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "ZPRAVA",
        canonical: "RIGHT",
        languages: &["cs"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "ZSATZINVEST",
        canonical: "RRI",
        languages: &["de"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "ZTESTI",
        canonical: "ZTEST",
        languages: &["fi"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "ZUFALLSBEREICH",
        canonical: "RANDBETWEEN",
        languages: &["de"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "ZUFALLSZAHL",
        canonical: "RAND",
        languages: &["de"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "ZVOLIT",
        canonical: "CHOOSE",
        languages: &["cs"],
    },
    // MS: excel/functions/phonetic-function
    LocalizedFunctionAlias {
        localized: "ZVUKOVÉ",
        canonical: "PHONETIC",
        languages: &["cs"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "ZW",
        canonical: "FV",
        languages: &["de"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "ZW2",
        canonical: "FVSCHEDULE",
        languages: &["de"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "ZWEIFAKULTÄT",
        canonical: "FACTDOUBLE",
        languages: &["de"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "ZZR",
        canonical: "NPER",
        languages: &["de"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "ZÄHLENWENNS",
        canonical: "COUNTIFS",
        languages: &["de"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "ZÍSKATKONTDATA",
        canonical: "GETPIVOTDATA",
        languages: &["cs"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "ZŁĄCZ.TEKST",
        canonical: "CONCAT",
        languages: &["pl"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "ZŁĄCZ.TEKSTY",
        canonical: "CONCATENATE",
        languages: &["pl"],
    },
    // MS: excel/functions/ztest-function
    LocalizedFunctionAlias {
        localized: "ZТЕСТ",
        canonical: "ZTEST",
        languages: &["ru"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "ÁR",
        canonical: "PRICE",
        languages: &["hu"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "ÁR.LEJÁRAT",
        canonical: "PRICEMAT",
        languages: &["hu"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "ÁR.LESZÁM",
        canonical: "PRICEDISC",
        languages: &["hu"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "ÁRABE",
        canonical: "ARABIC",
        languages: &["pt"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "ÁREAS",
        canonical: "AREAS",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "ÁTL.ELTÉRÉS",
        canonical: "AVEDEV",
        languages: &["hu"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "ÁTLAG",
        canonical: "AVERAGE",
        languages: &["hu"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "ÁTLAGA",
        canonical: "AVERAGEA",
        languages: &["hu"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "ÁTLAGHA",
        canonical: "AVERAGEIF",
        languages: &["hu"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "ÁTLAGHATÖBB",
        canonical: "AVERAGEIFS",
        languages: &["hu"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "ÁTVÁLT",
        canonical: "SWITCH",
        languages: &["hu"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ÄRFORMEL",
        canonical: "ISFORMULA",
        languages: &["sv"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ÄRJÄMN",
        canonical: "ISEVEN",
        languages: &["sv"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ÄRUDDA",
        canonical: "ISODD",
        languages: &["sv"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "ÅR",
        canonical: "YEAR",
        languages: &["da", "nb", "sv"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "ÅR.BRØK",
        canonical: "YEARFRAC",
        languages: &["da"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "ÅRDEL",
        canonical: "YEARFRAC",
        languages: &["nb", "sv"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "ÅRSAFSKRIVNING",
        canonical: "SYD",
        languages: &["da"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "ÅRSAVS",
        canonical: "SYD",
        languages: &["nb"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "ÅRSAVSKR",
        canonical: "SYD",
        languages: &["sv"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "ÅRSRÄNTA",
        canonical: "INTRATE",
        languages: &["sv"],
    },
    // MS: excel/functions/xmatch-function
    LocalizedFunctionAlias {
        localized: "ÇAPRAZEŞLEŞTİR",
        canonical: "XMATCH",
        languages: &["tr"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "ÇARPIKLIK",
        canonical: "SKEW",
        languages: &["tr"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "ÇARPIKLIK.P",
        canonical: "SKEW.P",
        languages: &["tr"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "ÇARPIM",
        canonical: "PRODUCT",
        languages: &["tr"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "ÇARPINIM",
        canonical: "FACT",
        languages: &["tr"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "ÇEVİR",
        canonical: "CONVERT",
        languages: &["tr"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "ÇOKETOPLA",
        canonical: "SUMIFS",
        languages: &["tr"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "ÇOKEĞER",
        canonical: "IFS",
        languages: &["tr"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "ÇOKEĞERMAK",
        canonical: "MAXIFS",
        languages: &["tr"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "ÇOKEĞERMİN",
        canonical: "MINIFS",
        languages: &["tr"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "ÇOKEĞERORTALAMA",
        canonical: "AVERAGEIFS",
        languages: &["tr"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "ÇOKEĞERSAY",
        canonical: "COUNTIFS",
        languages: &["tr"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "ÇOKTERİMLİ",
        canonical: "MULTINOMIAL",
        languages: &["tr"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "ÇİFT",
        canonical: "EVEN",
        languages: &["tr"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "ÇİFTAZALANBAKİYE",
        canonical: "DDB",
        languages: &["tr"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "ÇİFTFAKTÖR",
        canonical: "FACTDOUBLE",
        languages: &["tr"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ÇİFTMİ",
        canonical: "ISEVEN",
        languages: &["tr"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "É.FORMULA",
        canonical: "ISFORMULA",
        languages: &["pt"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "É.PGTO",
        canonical: "ISPMT",
        languages: &["pt"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "ÉCSRI",
        canonical: "VDB",
        languages: &["hu"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ÉFÓRMULA",
        canonical: "ISFORMULA",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ÉIMPAR",
        canonical: "ISODD",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ÉPAR",
        canonical: "ISEVEN",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "ÉPGTO",
        canonical: "ISPMT",
        languages: &["pt-BR"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "ÉRTÉK",
        canonical: "VALUE",
        languages: &["hu"],
    },
    // MS: excel/functions/amorlinc-function
    LocalizedFunctionAlias {
        localized: "ÉRTÉKCSÖKK",
        canonical: "AMORLINC",
        languages: &["hu"],
    },
    // MS: excel/functions/amordegrc-function
    LocalizedFunctionAlias {
        localized: "ÉRTÉKCSÖKK.TÉNYEZŐVEL",
        canonical: "AMORDEGRC",
        languages: &["hu"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "ÉS",
        canonical: "AND",
        languages: &["hu"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "ÉSZÖ",
        canonical: "SYD",
        languages: &["hu"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "ÉV",
        canonical: "YEAR",
        languages: &["hu"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ÉÍMPAR",
        canonical: "ISODD",
        languages: &["pt"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "ÍMPAR",
        canonical: "ODD",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/index-function
    LocalizedFunctionAlias {
        localized: "ÍNDICE",
        canonical: "INDEX",
        languages: &["pt", "pt-BR"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "ÓRA",
        canonical: "HOUR",
        languages: &["hu"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "ÓSM.NA.DWÓJK",
        canonical: "OCT2BIN",
        languages: &["pl"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "ÓSM.NA.DZIES",
        canonical: "OCT2DEC",
        languages: &["pl"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "ÓSM.NA.SZESN",
        canonical: "OCT2HEX",
        languages: &["pl"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "ÖDEME",
        canonical: "YIELD",
        languages: &["tr"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "ÖDEMEVADE",
        canonical: "YIELDMAT",
        languages: &["tr"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "ÖDEMEİND",
        canonical: "YIELDDISC",
        languages: &["tr"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "ÖNCEKİMETİN",
        canonical: "TEXTBEFORE",
        languages: &["tr"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "ÖSSZ.MUNKANAP",
        canonical: "NETWORKDAYS",
        languages: &["hu"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "ÖSSZ.MUNKANAP.INTL",
        canonical: "NETWORKDAYS.INTL",
        languages: &["hu"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "ÖSSZEFŰZ",
        canonical: "CONCATENATE",
        languages: &["hu"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "ÖSSZES.KAMAT",
        canonical: "CUMIPMT",
        languages: &["hu"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "ÖSSZES.TŐKERÉSZ",
        canonical: "CUMPRINC",
        languages: &["hu"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "ÖSSZESÍT",
        canonical: "AGGREGATE",
        languages: &["hu"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "ÖZDEŞ",
        canonical: "EXACT",
        languages: &["tr"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "ÖZELVEYA",
        canonical: "XOR",
        languages: &["tr"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "ÖZETVERİAL",
        canonical: "GETPIVOTDATA",
        languages: &["tr"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "ÚROKOVÁ.MÍRA",
        canonical: "RATE",
        languages: &["cs"],
    },
    // MS: excel/functions/exp-function
    LocalizedFunctionAlias {
        localized: "ÜS",
        canonical: "EXP",
        languages: &["tr"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "ÜSTEL.DAĞ",
        canonical: "EXPON.DIST",
        languages: &["tr"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "ÜSTELDAĞ",
        canonical: "EXPONDIST",
        languages: &["tr"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "ČAS",
        canonical: "TIME",
        languages: &["cs"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "ČASHODN",
        canonical: "TIMEVALUE",
        languages: &["cs"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "ČETNOSTI",
        canonical: "FREQUENCY",
        languages: &["cs"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "ČISTÁ.SOUČHODNOTA",
        canonical: "NPV",
        languages: &["cs"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "ČÁST",
        canonical: "MID",
        languages: &["cs"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "İLKEŞLENEN",
        canonical: "SWITCH",
        languages: &["tr"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "İNDİRİM",
        canonical: "DISC",
        languages: &["tr"],
    },
    // MS: excel/functions/index-function
    LocalizedFunctionAlias {
        localized: "İNDİS",
        canonical: "INDEX",
        languages: &["tr"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "İÇ_VERİM_ORANI",
        canonical: "IRR",
        languages: &["tr"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "İŞARET",
        canonical: "SIGN",
        languages: &["tr"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "İŞGÜNÜ",
        canonical: "WORKDAY",
        languages: &["tr"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "İŞGÜNÜ.ULUSL",
        canonical: "WORKDAY.INTL",
        languages: &["tr"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "ŘÁDEK",
        canonical: "ROW",
        languages: &["cs"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "ŘÁDKY",
        canonical: "ROWS",
        languages: &["cs"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "ŚREDNIA",
        canonical: "AVERAGE",
        languages: &["pl"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "ŚREDNIA.A",
        canonical: "AVERAGEA",
        languages: &["pl"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "ŚREDNIA.GEOMETRYCZNA",
        canonical: "GEOMEAN",
        languages: &["pl"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "ŚREDNIA.HARMONICZNA",
        canonical: "HARMEAN",
        languages: &["pl"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "ŚREDNIA.JEŻELI",
        canonical: "AVERAGEIF",
        languages: &["pl"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "ŚREDNIA.WARUNKÓW",
        canonical: "AVERAGEIFS",
        languages: &["pl"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "ŚREDNIA.WEWN",
        canonical: "TRIMMEAN",
        languages: &["pl"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "ŞİMDİ",
        canonical: "NOW",
        languages: &["tr"],
    },
    // MS: excel/functions/aggregate-function
    LocalizedFunctionAlias {
        localized: "АГРЕГАТ",
        canonical: "AGGREGATE",
        languages: &["ru"],
    },
    // MS: excel/functions/address-function
    LocalizedFunctionAlias {
        localized: "АДРЕС",
        canonical: "ADDRESS",
        languages: &["ru"],
    },
    // MS: excel/functions/amorlinc-function
    LocalizedFunctionAlias {
        localized: "АМОРУВ",
        canonical: "AMORLINC",
        languages: &["ru"],
    },
    // MS: excel/functions/amordegrc-function
    LocalizedFunctionAlias {
        localized: "АМОРУМ",
        canonical: "AMORDEGRC",
        languages: &["ru"],
    },
    // MS: excel/functions/sln-function
    LocalizedFunctionAlias {
        localized: "АПЛ",
        canonical: "SLN",
        languages: &["ru"],
    },
    // MS: excel/functions/arabic-function
    LocalizedFunctionAlias {
        localized: "АРАБСКОЕ",
        canonical: "ARABIC",
        languages: &["ru"],
    },
    // MS: excel/functions/syd-function
    LocalizedFunctionAlias {
        localized: "АСЧ",
        canonical: "SYD",
        languages: &["ru"],
    },
    // MS: excel/functions/bahttext-function
    LocalizedFunctionAlias {
        localized: "БАТТЕКСТ",
        canonical: "BAHTTEXT",
        languages: &["ru"],
    },
    // MS: excel/functions/dvar-function
    LocalizedFunctionAlias {
        localized: "БДДИСП",
        canonical: "DVAR",
        languages: &["ru"],
    },
    // MS: excel/functions/dvarp-function
    LocalizedFunctionAlias {
        localized: "БДДИСПП",
        canonical: "DVARP",
        languages: &["ru"],
    },
    // MS: excel/functions/dproduct-function
    LocalizedFunctionAlias {
        localized: "БДПРОИЗВЕД",
        canonical: "DPRODUCT",
        languages: &["ru"],
    },
    // MS: excel/functions/dsum-function
    LocalizedFunctionAlias {
        localized: "БДСУММ",
        canonical: "DSUM",
        languages: &["ru"],
    },
    // MS: excel/functions/besseli-function
    LocalizedFunctionAlias {
        localized: "БЕССЕЛЬ.I",
        canonical: "BESSELI",
        languages: &["ru"],
    },
    // MS: excel/functions/besselj-function
    LocalizedFunctionAlias {
        localized: "БЕССЕЛЬ.J",
        canonical: "BESSELJ",
        languages: &["ru"],
    },
    // MS: excel/functions/besselk-function
    LocalizedFunctionAlias {
        localized: "БЕССЕЛЬ.K",
        canonical: "BESSELK",
        languages: &["ru"],
    },
    // MS: excel/functions/bessely-function
    LocalizedFunctionAlias {
        localized: "БЕССЕЛЬ.Y",
        canonical: "BESSELY",
        languages: &["ru"],
    },
    // MS: excel/functions/beta-inv-function
    LocalizedFunctionAlias {
        localized: "БЕТА.ОБР",
        canonical: "BETA.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/beta-dist-function
    LocalizedFunctionAlias {
        localized: "БЕТА.РАСП",
        canonical: "BETA.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/betainv-function
    LocalizedFunctionAlias {
        localized: "БЕТАОБР",
        canonical: "BETAINV",
        languages: &["ru"],
    },
    // MS: excel/functions/betadist-function
    LocalizedFunctionAlias {
        localized: "БЕТАРАСП",
        canonical: "BETADIST",
        languages: &["ru"],
    },
    // MS: excel/functions/fvschedule-function
    LocalizedFunctionAlias {
        localized: "БЗРАСПИС",
        canonical: "FVSCHEDULE",
        languages: &["ru"],
    },
    // MS: excel/functions/dget-function
    LocalizedFunctionAlias {
        localized: "БИЗВЛЕЧЬ",
        canonical: "DGET",
        languages: &["ru"],
    },
    // MS: excel/functions/binom-inv-function
    LocalizedFunctionAlias {
        localized: "БИНОМ.ОБР",
        canonical: "BINOM.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/binom-dist-function
    LocalizedFunctionAlias {
        localized: "БИНОМ.РАСП",
        canonical: "BINOM.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/binom-dist-range-function
    LocalizedFunctionAlias {
        localized: "БИНОМ.РАСП.ДИАП",
        canonical: "BINOM.DIST.RANGE",
        languages: &["ru"],
    },
    // MS: excel/functions/binomdist-function
    LocalizedFunctionAlias {
        localized: "БИНОМРАСП",
        canonical: "BINOMDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/bitand-function
    LocalizedFunctionAlias {
        localized: "БИТ.И",
        canonical: "BITAND",
        languages: &["ru"],
    },
    // MS: excel/functions/bitor-function
    LocalizedFunctionAlias {
        localized: "БИТ.ИЛИ",
        canonical: "BITOR",
        languages: &["ru"],
    },
    // MS: excel/functions/bitxor-function
    LocalizedFunctionAlias {
        localized: "БИТ.ИСКЛИЛИ",
        canonical: "BITXOR",
        languages: &["ru"],
    },
    // MS: excel/functions/bitlshift-function
    LocalizedFunctionAlias {
        localized: "БИТ.СДВИГЛ",
        canonical: "BITLSHIFT",
        languages: &["ru"],
    },
    // MS: excel/functions/bitrshift-function
    LocalizedFunctionAlias {
        localized: "БИТ.СДВИГП",
        canonical: "BITRSHIFT",
        languages: &["ru"],
    },
    // MS: excel/functions/fv-function
    LocalizedFunctionAlias {
        localized: "БС",
        canonical: "FV",
        languages: &["ru"],
    },
    // MS: excel/functions/dcount-function
    LocalizedFunctionAlias {
        localized: "БСЧЁТ",
        canonical: "DCOUNT",
        languages: &["ru"],
    },
    // MS: excel/functions/dcounta-function
    LocalizedFunctionAlias {
        localized: "БСЧЁТА",
        canonical: "DCOUNTA",
        languages: &["ru"],
    },
    // MS: excel/functions/webservice-function
    LocalizedFunctionAlias {
        localized: "ВЕБСЛУЖБА",
        canonical: "WEBSERVICE",
        languages: &["ru"],
    },
    // MS: excel/functions/weibull-function
    LocalizedFunctionAlias {
        localized: "ВЕЙБУЛЛ",
        canonical: "WEIBULL",
        languages: &["ru"],
    },
    // MS: excel/functions/weibull-dist-function
    LocalizedFunctionAlias {
        localized: "ВЕЙБУЛЛ.РАСП",
        canonical: "WEIBULL.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/prob-function
    LocalizedFunctionAlias {
        localized: "ВЕРОЯТНОСТЬ",
        canonical: "PROB",
        languages: &["ru"],
    },
    // MS: excel/functions/oct2bin-function
    LocalizedFunctionAlias {
        localized: "ВОСЬМ.В.ДВ",
        canonical: "OCT2BIN",
        languages: &["ru"],
    },
    // MS: excel/functions/oct2dec-function
    LocalizedFunctionAlias {
        localized: "ВОСЬМ.В.ДЕС",
        canonical: "OCT2DEC",
        languages: &["ru"],
    },
    // MS: excel/functions/oct2hex-function
    LocalizedFunctionAlias {
        localized: "ВОСЬМ.В.ШЕСТН",
        canonical: "OCT2HEX",
        languages: &["ru"],
    },
    // MS: excel/functions/vlookup-function
    LocalizedFunctionAlias {
        localized: "ВПР",
        canonical: "VLOOKUP",
        languages: &["ru"],
    },
    // MS: excel/functions/timevalue-function
    LocalizedFunctionAlias {
        localized: "ВРЕМЗНАЧ",
        canonical: "TIMEVALUE",
        languages: &["ru"],
    },
    // MS: excel/functions/time-function
    LocalizedFunctionAlias {
        localized: "ВРЕМЯ",
        canonical: "TIME",
        languages: &["ru"],
    },
    // MS: excel/functions/irr-function
    LocalizedFunctionAlias {
        localized: "ВСД",
        canonical: "IRR",
        languages: &["ru"],
    },
    // MS: excel/functions/vstack-function
    LocalizedFunctionAlias {
        localized: "ВСТОЛБИК",
        canonical: "VSTACK",
        languages: &["ru"],
    },
    // MS: excel/functions/choose-function
    LocalizedFunctionAlias {
        localized: "ВЫБОР",
        canonical: "CHOOSE",
        languages: &["ru"],
    },
    // MS: excel/functions/gamma-function
    LocalizedFunctionAlias {
        localized: "ГАММА",
        canonical: "GAMMA",
        languages: &["ru"],
    },
    // MS: excel/functions/gamma-inv-function
    LocalizedFunctionAlias {
        localized: "ГАММА.ОБР",
        canonical: "GAMMA.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/gamma-dist-function
    LocalizedFunctionAlias {
        localized: "ГАММА.РАСП",
        canonical: "GAMMA.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/gammaln-function
    LocalizedFunctionAlias {
        localized: "ГАММАНЛОГ",
        canonical: "GAMMALN",
        languages: &["ru"],
    },
    // MS: excel/functions/gammaln-precise-function
    LocalizedFunctionAlias {
        localized: "ГАММАНЛОГ.ТОЧН",
        canonical: "GAMMALN.PRECISE",
        languages: &["ru"],
    },
    // MS: excel/functions/gammainv-function
    LocalizedFunctionAlias {
        localized: "ГАММАОБР",
        canonical: "GAMMAINV",
        languages: &["ru"],
    },
    // MS: excel/functions/gammadist-function
    LocalizedFunctionAlias {
        localized: "ГАММАРАСП",
        canonical: "GAMMADIST",
        languages: &["ru"],
    },
    // MS: excel/functions/gauss-function
    LocalizedFunctionAlias {
        localized: "ГАУСС",
        canonical: "GAUSS",
        languages: &["ru"],
    },
    // MS: excel/functions/hypgeom-dist-function
    LocalizedFunctionAlias {
        localized: "ГИПЕРГЕОМ.РАСП",
        canonical: "HYPGEOM.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/hypgeomdist-function
    LocalizedFunctionAlias {
        localized: "ГИПЕРГЕОМЕТ",
        canonical: "HYPGEOMDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/hyperlink-function
    LocalizedFunctionAlias {
        localized: "ГИПЕРССЫЛКА",
        canonical: "HYPERLINK",
        languages: &["ru"],
    },
    // MS: excel/functions/year-function
    LocalizedFunctionAlias {
        localized: "ГОД",
        canonical: "YEAR",
        languages: &["ru"],
    },
    // MS: excel/functions/hlookup-function
    LocalizedFunctionAlias {
        localized: "ГПР",
        canonical: "HLOOKUP",
        languages: &["ru"],
    },
    // MS: excel/functions/degrees-function
    LocalizedFunctionAlias {
        localized: "ГРАДУСЫ",
        canonical: "DEGREES",
        languages: &["ru"],
    },
    // MS: excel/functions/hstack-function
    LocalizedFunctionAlias {
        localized: "ГСТОЛБИК",
        canonical: "HSTACK",
        languages: &["ru"],
    },
    // MS: excel/functions/date-function
    LocalizedFunctionAlias {
        localized: "ДАТА",
        canonical: "DATE",
        languages: &["ru"],
    },
    // MS: excel/functions/datevalue-function
    LocalizedFunctionAlias {
        localized: "ДАТАЗНАЧ",
        canonical: "DATEVALUE",
        languages: &["ru"],
    },
    // MS: excel/functions/couppcd-function
    LocalizedFunctionAlias {
        localized: "ДАТАКУПОНДО",
        canonical: "COUPPCD",
        languages: &["ru"],
    },
    // MS: excel/functions/coupncd-function
    LocalizedFunctionAlias {
        localized: "ДАТАКУПОНПОСЛЕ",
        canonical: "COUPNCD",
        languages: &["ru"],
    },
    // MS: excel/functions/edate-function
    LocalizedFunctionAlias {
        localized: "ДАТАМЕС",
        canonical: "EDATE",
        languages: &["ru"],
    },
    // MS: excel/functions/bin2oct-function
    LocalizedFunctionAlias {
        localized: "ДВ.В.ВОСЬМ",
        canonical: "BIN2OCT",
        languages: &["ru"],
    },
    // MS: excel/functions/bin2dec-function
    LocalizedFunctionAlias {
        localized: "ДВ.В.ДЕС",
        canonical: "BIN2DEC",
        languages: &["ru"],
    },
    // MS: excel/functions/bin2hex-function
    LocalizedFunctionAlias {
        localized: "ДВ.В.ШЕСТН",
        canonical: "BIN2HEX",
        languages: &["ru"],
    },
    // MS: excel/functions/indirect-function
    LocalizedFunctionAlias {
        localized: "ДВССЫЛ",
        canonical: "INDIRECT",
        languages: &["ru"],
    },
    // MS: excel/functions/factdouble-function
    LocalizedFunctionAlias {
        localized: "ДВФАКТР",
        canonical: "FACTDOUBLE",
        languages: &["ru"],
    },
    // MS: excel/functions/ddb-function
    LocalizedFunctionAlias {
        localized: "ДДОБ",
        canonical: "DDB",
        languages: &["ru"],
    },
    // MS: excel/functions/delta-function
    LocalizedFunctionAlias {
        localized: "ДЕЛЬТА",
        canonical: "DELTA",
        languages: &["ru"],
    },
    // MS: excel/functions/day-function
    LocalizedFunctionAlias {
        localized: "ДЕНЬ",
        canonical: "DAY",
        languages: &["ru"],
    },
    // MS: excel/functions/weekday-function
    LocalizedFunctionAlias {
        localized: "ДЕНЬНЕД",
        canonical: "WEEKDAY",
        languages: &["ru"],
    },
    // MS: excel/functions/decimal-function
    LocalizedFunctionAlias {
        localized: "ДЕС",
        canonical: "DECIMAL",
        languages: &["ru"],
    },
    // MS: excel/functions/dec2oct-function
    LocalizedFunctionAlias {
        localized: "ДЕС.В.ВОСЬМ",
        canonical: "DEC2OCT",
        languages: &["ru"],
    },
    // MS: excel/functions/dec2bin-function
    LocalizedFunctionAlias {
        localized: "ДЕС.В.ДВ",
        canonical: "DEC2BIN",
        languages: &["ru"],
    },
    // MS: excel/functions/dec2hex-function
    LocalizedFunctionAlias {
        localized: "ДЕС.В.ШЕСТН",
        canonical: "DEC2HEX",
        languages: &["ru"],
    },
    // MS: excel/functions/var-function
    LocalizedFunctionAlias {
        localized: "ДИСП",
        canonical: "VAR",
        languages: &["ru"],
    },
    // MS: excel/functions/var-s-function
    LocalizedFunctionAlias {
        localized: "ДИСП.В",
        canonical: "VAR.S",
        languages: &["ru"],
    },
    // MS: excel/functions/var-p-function
    LocalizedFunctionAlias {
        localized: "ДИСП.Г",
        canonical: "VAR.P",
        languages: &["ru"],
    },
    // MS: excel/functions/vara-function
    LocalizedFunctionAlias {
        localized: "ДИСПА",
        canonical: "VARA",
        languages: &["ru"],
    },
    // MS: excel/functions/varp-function
    LocalizedFunctionAlias {
        localized: "ДИСПР",
        canonical: "VARP",
        languages: &["ru"],
    },
    // MS: excel/functions/varpa-function
    LocalizedFunctionAlias {
        localized: "ДИСПРА",
        canonical: "VARPA",
        languages: &["ru"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "ДЛИНБ",
        canonical: "LENB",
        languages: &["ru"],
    },
    // MS: excel/functions/duration-function
    LocalizedFunctionAlias {
        localized: "ДЛИТ",
        canonical: "DURATION",
        languages: &["ru"],
    },
    // MS: excel/functions/len-function
    LocalizedFunctionAlias {
        localized: "ДЛСТР",
        canonical: "LEN",
        languages: &["ru"],
    },
    // MS: excel/functions/dmax-function
    LocalizedFunctionAlias {
        localized: "ДМАКС",
        canonical: "DMAX",
        languages: &["ru"],
    },
    // MS: excel/functions/dmin-function
    LocalizedFunctionAlias {
        localized: "ДМИН",
        canonical: "DMIN",
        languages: &["ru"],
    },
    // MS: excel/functions/days360-function
    LocalizedFunctionAlias {
        localized: "ДНЕЙ360",
        canonical: "DAYS360",
        languages: &["ru"],
    },
    // MS: excel/functions/coupdays-function
    LocalizedFunctionAlias {
        localized: "ДНЕЙКУПОН",
        canonical: "COUPDAYS",
        languages: &["ru"],
    },
    // MS: excel/functions/coupdaybs-function
    LocalizedFunctionAlias {
        localized: "ДНЕЙКУПОНДО",
        canonical: "COUPDAYBS",
        languages: &["ru"],
    },
    // MS: excel/functions/coupdaysnc-function
    LocalizedFunctionAlias {
        localized: "ДНЕЙКУПОНПОСЛЕ",
        canonical: "COUPDAYSNC",
        languages: &["ru"],
    },
    // MS: excel/functions/days-function
    LocalizedFunctionAlias {
        localized: "ДНИ",
        canonical: "DAYS",
        languages: &["ru"],
    },
    // MS: excel/functions/confidence-function
    LocalizedFunctionAlias {
        localized: "ДОВЕРИТ",
        canonical: "CONFIDENCE",
        languages: &["ru"],
    },
    // MS: excel/functions/confidence-norm-function
    LocalizedFunctionAlias {
        localized: "ДОВЕРИТ.НОРМ",
        canonical: "CONFIDENCE.NORM",
        languages: &["ru"],
    },
    // MS: excel/functions/confidence-t-function
    LocalizedFunctionAlias {
        localized: "ДОВЕРИТ.СТЬЮДЕНТ",
        canonical: "CONFIDENCE.T",
        languages: &["ru"],
    },
    // MS: excel/functions/yearfrac-function
    LocalizedFunctionAlias {
        localized: "ДОЛЯГОДА",
        canonical: "YEARFRAC",
        languages: &["ru"],
    },
    // MS: excel/functions/yield-function
    LocalizedFunctionAlias {
        localized: "ДОХОД",
        canonical: "YIELD",
        languages: &["ru"],
    },
    // MS: excel/functions/tbillyield-function
    LocalizedFunctionAlias {
        localized: "ДОХОДКЧЕК",
        canonical: "TBILLYIELD",
        languages: &["ru"],
    },
    // MS: excel/functions/oddfyield-function
    LocalizedFunctionAlias {
        localized: "ДОХОДПЕРВНЕРЕГ",
        canonical: "ODDFYIELD",
        languages: &["ru"],
    },
    // MS: excel/functions/yieldmat-function
    LocalizedFunctionAlias {
        localized: "ДОХОДПОГАШ",
        canonical: "YIELDMAT",
        languages: &["ru"],
    },
    // MS: excel/functions/oddlyield-function
    LocalizedFunctionAlias {
        localized: "ДОХОДПОСЛНЕРЕГ",
        canonical: "ODDLYIELD",
        languages: &["ru"],
    },
    // MS: excel/functions/yielddisc-function
    LocalizedFunctionAlias {
        localized: "ДОХОДСКИДКА",
        canonical: "YIELDDISC",
        languages: &["ru"],
    },
    // MS: excel/functions/rtd-function
    LocalizedFunctionAlias {
        localized: "ДРВ",
        canonical: "RTD",
        languages: &["ru"],
    },
    // MS: excel/functions/daverage-function
    LocalizedFunctionAlias {
        localized: "ДСРЗНАЧ",
        canonical: "DAVERAGE",
        languages: &["ru"],
    },
    // MS: excel/functions/dstdev-function
    LocalizedFunctionAlias {
        localized: "ДСТАНДОТКЛ",
        canonical: "DSTDEV",
        languages: &["ru"],
    },
    // MS: excel/functions/dstdevp-function
    LocalizedFunctionAlias {
        localized: "ДСТАНДОТКЛП",
        canonical: "DSTDEVP",
        languages: &["ru"],
    },
    // MS: excel/functions/erfc-function
    LocalizedFunctionAlias {
        localized: "ДФОШ",
        canonical: "ERFC",
        languages: &["ru"],
    },
    // MS: excel/functions/erfc-precise-function
    LocalizedFunctionAlias {
        localized: "ДФОШ.ТОЧН",
        canonical: "ERFC.PRECISE",
        languages: &["ru"],
    },
    // MS: excel/functions/isodd-function
    LocalizedFunctionAlias {
        localized: "ЕНЕЧЁТ",
        canonical: "ISODD",
        languages: &["ru"],
    },
    // MS: excel/functions/if-function
    LocalizedFunctionAlias {
        localized: "ЕСЛИ",
        canonical: "IF",
        languages: &["ru"],
    },
    // MS: excel/functions/iferror-function
    LocalizedFunctionAlias {
        localized: "ЕСЛИОШИБКА",
        canonical: "IFERROR",
        languages: &["ru"],
    },
    // MS: excel/functions/ifna-function
    LocalizedFunctionAlias {
        localized: "ЕСНД",
        canonical: "IFNA",
        languages: &["ru"],
    },
    // MS: excel/functions/isformula-function
    LocalizedFunctionAlias {
        localized: "ЕФОРМУЛА",
        canonical: "ISFORMULA",
        languages: &["ru"],
    },
    // MS: excel/functions/iseven-function
    LocalizedFunctionAlias {
        localized: "ЕЧЁТН",
        canonical: "ISEVEN",
        languages: &["ru"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ЗАМЕНИТЬ",
        canonical: "REPLACE",
        languages: &["ru"],
    },
    // MS: excel/functions/replace-function
    LocalizedFunctionAlias {
        localized: "ЗАМЕНИТЬБ",
        canonical: "REPLACEB",
        languages: &["ru"],
    },
    // MS: excel/functions/sign-function
    LocalizedFunctionAlias {
        localized: "ЗНАК",
        canonical: "SIGN",
        languages: &["ru"],
    },
    // MS: excel/functions/value-function
    LocalizedFunctionAlias {
        localized: "ЗНАЧЕН",
        canonical: "VALUE",
        languages: &["ru"],
    },
    // MS: excel/functions/valuetotext-function
    LocalizedFunctionAlias {
        localized: "ЗНАЧЕНИЕВТЕКСТ",
        canonical: "VALUETOTEXT",
        languages: &["ru"],
    },
    // MS: excel/functions/and-function
    LocalizedFunctionAlias {
        localized: "И",
        canonical: "AND",
        languages: &["ru"],
    },
    // MS: excel/functions/or-function
    LocalizedFunctionAlias {
        localized: "ИЛИ",
        canonical: "OR",
        languages: &["ru"],
    },
    // MS: excel/functions/index-function
    LocalizedFunctionAlias {
        localized: "ИНДЕКС",
        canonical: "INDEX",
        languages: &["ru"],
    },
    // MS: excel/functions/intrate-function
    LocalizedFunctionAlias {
        localized: "ИНОРМА",
        canonical: "INTRATE",
        languages: &["ru"],
    },
    // MS: excel/functions/info-function
    LocalizedFunctionAlias {
        localized: "ИНФОРМ",
        canonical: "INFO",
        languages: &["ru"],
    },
    // MS: excel/functions/xor-function
    LocalizedFunctionAlias {
        localized: "ИСКЛИЛИ",
        canonical: "XOR",
        languages: &["ru"],
    },
    // MS: excel/functions/true-function
    LocalizedFunctionAlias {
        localized: "ИСТИНА",
        canonical: "TRUE",
        languages: &["ru"],
    },
    // MS: excel/functions/devsq-function
    LocalizedFunctionAlias {
        localized: "КВАДРОТКЛ",
        canonical: "DEVSQ",
        languages: &["ru"],
    },
    // MS: excel/functions/quartile-function
    LocalizedFunctionAlias {
        localized: "КВАРТИЛЬ",
        canonical: "QUARTILE",
        languages: &["ru"],
    },
    // MS: excel/functions/quartile-inc-function
    LocalizedFunctionAlias {
        localized: "КВАРТИЛЬ.ВКЛ",
        canonical: "QUARTILE.INC",
        languages: &["ru"],
    },
    // MS: excel/functions/quartile-exc-function
    LocalizedFunctionAlias {
        localized: "КВАРТИЛЬ.ИСКЛ",
        canonical: "QUARTILE.EXC",
        languages: &["ru"],
    },
    // MS: excel/functions/rsq-function
    LocalizedFunctionAlias {
        localized: "КВПИРСОН",
        canonical: "RSQ",
        languages: &["ru"],
    },
    // MS: excel/functions/covar-function
    LocalizedFunctionAlias {
        localized: "КОВАР",
        canonical: "COVAR",
        languages: &["ru"],
    },
    // MS: excel/functions/covariance-s-function
    LocalizedFunctionAlias {
        localized: "КОВАРИАЦИЯ.В",
        canonical: "COVARIANCE.S",
        languages: &["ru"],
    },
    // MS: excel/functions/covariance-p-function
    LocalizedFunctionAlias {
        localized: "КОВАРИАЦИЯ.Г",
        canonical: "COVARIANCE.P",
        languages: &["ru"],
    },
    // MS: excel/functions/encodeurl-function
    LocalizedFunctionAlias {
        localized: "КОДИР.URL",
        canonical: "ENCODEURL",
        languages: &["ru"],
    },
    // MS: excel/functions/code-function
    LocalizedFunctionAlias {
        localized: "КОДСИМВ",
        canonical: "CODE",
        languages: &["ru"],
    },
    // MS: excel/functions/complex-function
    LocalizedFunctionAlias {
        localized: "КОМПЛЕКСН",
        canonical: "COMPLEX",
        languages: &["ru"],
    },
    // MS: excel/functions/eomonth-function
    LocalizedFunctionAlias {
        localized: "КОНМЕСЯЦА",
        canonical: "EOMONTH",
        languages: &["ru"],
    },
    // MS: excel/functions/sqrt-function
    LocalizedFunctionAlias {
        localized: "КОРЕНЬ",
        canonical: "SQRT",
        languages: &["ru"],
    },
    // MS: excel/functions/sqrtpi-function
    LocalizedFunctionAlias {
        localized: "КОРЕНЬПИ",
        canonical: "SQRTPI",
        languages: &["ru"],
    },
    // MS: excel/functions/correl-function
    LocalizedFunctionAlias {
        localized: "КОРРЕЛ",
        canonical: "CORREL",
        languages: &["ru"],
    },
    // MS: excel/functions/nper-function
    LocalizedFunctionAlias {
        localized: "КПЕР",
        canonical: "NPER",
        languages: &["ru"],
    },
    // MS: excel/functions/critbinom-function
    LocalizedFunctionAlias {
        localized: "КРИТБИНОМ",
        canonical: "CRITBINOM",
        languages: &["ru"],
    },
    // MS: excel/functions/cubevalue-function
    LocalizedFunctionAlias {
        localized: "КУБЗНАЧЕНИЕ",
        canonical: "CUBEVALUE",
        languages: &["ru"],
    },
    // MS: excel/functions/cubeset-function
    LocalizedFunctionAlias {
        localized: "КУБМНОЖ",
        canonical: "CUBESET",
        languages: &["ru"],
    },
    // MS: excel/functions/cuberankedmember-function
    LocalizedFunctionAlias {
        localized: "КУБПОРЭЛЕМЕНТ",
        canonical: "CUBERANKEDMEMBER",
        languages: &["ru"],
    },
    // MS: excel/functions/cubememberproperty-function
    LocalizedFunctionAlias {
        localized: "КУБСВОЙСТВОЭЛЕМЕНТА",
        canonical: "CUBEMEMBERPROPERTY",
        languages: &["ru"],
    },
    // MS: excel/functions/cubesetcount-function
    LocalizedFunctionAlias {
        localized: "КУБЧИСЛОЭЛМНОЖ",
        canonical: "CUBESETCOUNT",
        languages: &["ru"],
    },
    // MS: excel/functions/cubemember-function
    LocalizedFunctionAlias {
        localized: "КУБЭЛЕМЕНТ",
        canonical: "CUBEMEMBER",
        languages: &["ru"],
    },
    // MS: excel/functions/cubekpimember-function
    LocalizedFunctionAlias {
        localized: "КУБЭЛЕМЕНТКИП",
        canonical: "CUBEKPIMEMBER",
        languages: &["ru"],
    },
    // MS: excel/functions/logest-function
    LocalizedFunctionAlias {
        localized: "ЛГРФПРИБЛ",
        canonical: "LOGEST",
        languages: &["ru"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "ЛЕВБ",
        canonical: "LEFTB",
        languages: &["ru"],
    },
    // MS: excel/functions/left-function
    LocalizedFunctionAlias {
        localized: "ЛЕВСИМВ",
        canonical: "LEFT",
        languages: &["ru"],
    },
    // MS: excel/functions/linest-function
    LocalizedFunctionAlias {
        localized: "ЛИНЕЙН",
        canonical: "LINEST",
        languages: &["ru"],
    },
    // MS: excel/functions/sheet-function
    LocalizedFunctionAlias {
        localized: "ЛИСТ",
        canonical: "SHEET",
        languages: &["ru"],
    },
    // MS: excel/functions/sheets-function
    LocalizedFunctionAlias {
        localized: "ЛИСТЫ",
        canonical: "SHEETS",
        languages: &["ru"],
    },
    // MS: excel/functions/lognorm-inv-function
    LocalizedFunctionAlias {
        localized: "ЛОГНОРМ.ОБР",
        canonical: "LOGNORM.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/lognorm-dist-function
    LocalizedFunctionAlias {
        localized: "ЛОГНОРМ.РАСП",
        canonical: "LOGNORM.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/loginv-function
    LocalizedFunctionAlias {
        localized: "ЛОГНОРМОБР",
        canonical: "LOGINV",
        languages: &["ru"],
    },
    // MS: excel/functions/lognormdist-function
    LocalizedFunctionAlias {
        localized: "ЛОГНОРМРАСП",
        canonical: "LOGNORMDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/false-function
    LocalizedFunctionAlias {
        localized: "ЛОЖЬ",
        canonical: "FALSE",
        languages: &["ru"],
    },
    // MS: excel/functions/lambda-function
    LocalizedFunctionAlias {
        localized: "ЛЯМБДА",
        canonical: "LAMBDA",
        languages: &["ru"],
    },
    // MS: excel/functions/max-function
    LocalizedFunctionAlias {
        localized: "МАКС",
        canonical: "MAX",
        languages: &["ru"],
    },
    // MS: excel/functions/maxa-function
    LocalizedFunctionAlias {
        localized: "МАКСА",
        canonical: "MAXA",
        languages: &["ru"],
    },
    // MS: excel/functions/maxifs-function
    LocalizedFunctionAlias {
        localized: "МАКСЕСЛИ",
        canonical: "MAXIFS",
        languages: &["ru"],
    },
    // MS: excel/functions/arraytotext-function
    LocalizedFunctionAlias {
        localized: "МАССИВВТЕКСТ",
        canonical: "ARRAYTOTEXT",
        languages: &["ru"],
    },
    // MS: excel/functions/mirr-function
    LocalizedFunctionAlias {
        localized: "МВСД",
        canonical: "MIRR",
        languages: &["ru"],
    },
    // MS: excel/functions/mduration-function
    LocalizedFunctionAlias {
        localized: "МДЛИТ",
        canonical: "MDURATION",
        languages: &["ru"],
    },
    // MS: excel/functions/median-function
    LocalizedFunctionAlias {
        localized: "МЕДИАНА",
        canonical: "MEDIAN",
        languages: &["ru"],
    },
    // MS: excel/functions/munit-function
    LocalizedFunctionAlias {
        localized: "МЕДИН",
        canonical: "MUNIT",
        languages: &["ru"],
    },
    // MS: excel/functions/month-function
    LocalizedFunctionAlias {
        localized: "МЕСЯЦ",
        canonical: "MONTH",
        languages: &["ru"],
    },
    // MS: excel/functions/min-function
    LocalizedFunctionAlias {
        localized: "МИН",
        canonical: "MIN",
        languages: &["ru"],
    },
    // MS: excel/functions/mina-function
    LocalizedFunctionAlias {
        localized: "МИНА",
        canonical: "MINA",
        languages: &["ru"],
    },
    // MS: excel/functions/minifs-function
    LocalizedFunctionAlias {
        localized: "МИНЕСЛИ",
        canonical: "MINIFS",
        languages: &["ru"],
    },
    // MS: excel/functions/minute-function
    LocalizedFunctionAlias {
        localized: "МИНУТЫ",
        canonical: "MINUTE",
        languages: &["ru"],
    },
    // MS: excel/functions/imabs-function
    LocalizedFunctionAlias {
        localized: "МНИМ.ABS",
        canonical: "IMABS",
        languages: &["ru"],
    },
    // MS: excel/functions/imcos-function
    LocalizedFunctionAlias {
        localized: "МНИМ.COS",
        canonical: "IMCOS",
        languages: &["ru"],
    },
    // MS: excel/functions/imcosh-function
    LocalizedFunctionAlias {
        localized: "МНИМ.COSH",
        canonical: "IMCOSH",
        languages: &["ru"],
    },
    // MS: excel/functions/imcot-function
    LocalizedFunctionAlias {
        localized: "МНИМ.COT",
        canonical: "IMCOT",
        languages: &["ru"],
    },
    // MS: excel/functions/imcsc-function
    LocalizedFunctionAlias {
        localized: "МНИМ.CSC",
        canonical: "IMCSC",
        languages: &["ru"],
    },
    // MS: excel/functions/imcsch-function
    LocalizedFunctionAlias {
        localized: "МНИМ.CSCH",
        canonical: "IMCSCH",
        languages: &["ru"],
    },
    // MS: excel/functions/imexp-function
    LocalizedFunctionAlias {
        localized: "МНИМ.EXP",
        canonical: "IMEXP",
        languages: &["ru"],
    },
    // MS: excel/functions/imln-function
    LocalizedFunctionAlias {
        localized: "МНИМ.LN",
        canonical: "IMLN",
        languages: &["ru"],
    },
    // MS: excel/functions/imlog10-function
    LocalizedFunctionAlias {
        localized: "МНИМ.LOG10",
        canonical: "IMLOG10",
        languages: &["ru"],
    },
    // MS: excel/functions/imlog2-function
    LocalizedFunctionAlias {
        localized: "МНИМ.LOG2",
        canonical: "IMLOG2",
        languages: &["ru"],
    },
    // MS: excel/functions/imsec-function
    LocalizedFunctionAlias {
        localized: "МНИМ.SEC",
        canonical: "IMSEC",
        languages: &["ru"],
    },
    // MS: excel/functions/imsech-function
    LocalizedFunctionAlias {
        localized: "МНИМ.SECH",
        canonical: "IMSECH",
        languages: &["ru"],
    },
    // MS: excel/functions/imsin-function
    LocalizedFunctionAlias {
        localized: "МНИМ.SIN",
        canonical: "IMSIN",
        languages: &["ru"],
    },
    // MS: excel/functions/imsinh-function
    LocalizedFunctionAlias {
        localized: "МНИМ.SINH",
        canonical: "IMSINH",
        languages: &["ru"],
    },
    // MS: excel/functions/imtan-function
    LocalizedFunctionAlias {
        localized: "МНИМ.TAN",
        canonical: "IMTAN",
        languages: &["ru"],
    },
    // MS: excel/functions/imargument-function
    LocalizedFunctionAlias {
        localized: "МНИМ.АРГУМЕНТ",
        canonical: "IMARGUMENT",
        languages: &["ru"],
    },
    // MS: excel/functions/imreal-function
    LocalizedFunctionAlias {
        localized: "МНИМ.ВЕЩ",
        canonical: "IMREAL",
        languages: &["ru"],
    },
    // MS: excel/functions/imdiv-function
    LocalizedFunctionAlias {
        localized: "МНИМ.ДЕЛ",
        canonical: "IMDIV",
        languages: &["ru"],
    },
    // MS: excel/functions/imsqrt-function
    LocalizedFunctionAlias {
        localized: "МНИМ.КОРЕНЬ",
        canonical: "IMSQRT",
        languages: &["ru"],
    },
    // MS: excel/functions/improduct-function
    LocalizedFunctionAlias {
        localized: "МНИМ.ПРОИЗВЕД",
        canonical: "IMPRODUCT",
        languages: &["ru"],
    },
    // MS: excel/functions/imsub-function
    LocalizedFunctionAlias {
        localized: "МНИМ.РАЗН",
        canonical: "IMSUB",
        languages: &["ru"],
    },
    // MS: excel/functions/imconjugate-function
    LocalizedFunctionAlias {
        localized: "МНИМ.СОПРЯЖ",
        canonical: "IMCONJUGATE",
        languages: &["ru"],
    },
    // MS: excel/functions/impower-function
    LocalizedFunctionAlias {
        localized: "МНИМ.СТЕПЕНЬ",
        canonical: "IMPOWER",
        languages: &["ru"],
    },
    // MS: excel/functions/imsum-function
    LocalizedFunctionAlias {
        localized: "МНИМ.СУММ",
        canonical: "IMSUM",
        languages: &["ru"],
    },
    // MS: excel/functions/imaginary-function
    LocalizedFunctionAlias {
        localized: "МНИМ.ЧАСТЬ",
        canonical: "IMAGINARY",
        languages: &["ru"],
    },
    // MS: excel/functions/minverse-function
    LocalizedFunctionAlias {
        localized: "МОБР",
        canonical: "MINVERSE",
        languages: &["ru"],
    },
    // MS: excel/functions/mode-function
    LocalizedFunctionAlias {
        localized: "МОДА",
        canonical: "MODE",
        languages: &["ru"],
    },
    // MS: excel/functions/mode-mult-function
    LocalizedFunctionAlias {
        localized: "МОДА.НСК",
        canonical: "MODE.MULT",
        languages: &["ru"],
    },
    // MS: excel/functions/mode-sngl-function
    LocalizedFunctionAlias {
        localized: "МОДА.ОДН",
        canonical: "MODE.SNGL",
        languages: &["ru"],
    },
    // MS: excel/functions/mdeterm-function
    LocalizedFunctionAlias {
        localized: "МОПРЕД",
        canonical: "MDETERM",
        languages: &["ru"],
    },
    // MS: excel/functions/multinomial-function
    LocalizedFunctionAlias {
        localized: "МУЛЬТИНОМ",
        canonical: "MULTINOMIAL",
        languages: &["ru"],
    },
    // MS: excel/functions/mmult-function
    LocalizedFunctionAlias {
        localized: "МУМНОЖ",
        canonical: "MMULT",
        languages: &["ru"],
    },
    // MS: excel/functions/large-function
    LocalizedFunctionAlias {
        localized: "НАИБОЛЬШИЙ",
        canonical: "LARGE",
        languages: &["ru"],
    },
    // MS: excel/functions/small-function
    LocalizedFunctionAlias {
        localized: "НАИМЕНЬШИЙ",
        canonical: "SMALL",
        languages: &["ru"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "НАЙТИ",
        canonical: "FIND",
        languages: &["ru"],
    },
    // MS: topic/c7912941-af2a-4bdf-a553-d0d89b0a0628
    LocalizedFunctionAlias {
        localized: "НАЙТИБ",
        canonical: "FINDB",
        languages: &["ru"],
    },
    // MS: excel/functions/slope-function
    LocalizedFunctionAlias {
        localized: "НАКЛОН",
        canonical: "SLOPE",
        languages: &["ru"],
    },
    // MS: excel/functions/accrint-function
    LocalizedFunctionAlias {
        localized: "НАКОПДОХОД",
        canonical: "ACCRINT",
        languages: &["ru"],
    },
    // MS: excel/functions/accrintm-function
    LocalizedFunctionAlias {
        localized: "НАКОПДОХОДПОГАШ",
        canonical: "ACCRINTM",
        languages: &["ru"],
    },
    // MS: excel/functions/na-function
    LocalizedFunctionAlias {
        localized: "НД",
        canonical: "NA",
        languages: &["ru"],
    },
    // MS: excel/functions/not-function
    LocalizedFunctionAlias {
        localized: "НЕ",
        canonical: "NOT",
        languages: &["ru"],
    },
    // MS: excel/functions/odd-function
    LocalizedFunctionAlias {
        localized: "НЕЧЁТ",
        canonical: "ODD",
        languages: &["ru"],
    },
    // MS: excel/functions/gcd-function
    LocalizedFunctionAlias {
        localized: "НОД",
        canonical: "GCD",
        languages: &["ru"],
    },
    // MS: excel/functions/lcm-function
    LocalizedFunctionAlias {
        localized: "НОК",
        canonical: "LCM",
        languages: &["ru"],
    },
    // MS: excel/functions/nominal-function
    LocalizedFunctionAlias {
        localized: "НОМИНАЛ",
        canonical: "NOMINAL",
        languages: &["ru"],
    },
    // MS: excel/functions/weeknum-function
    LocalizedFunctionAlias {
        localized: "НОМНЕДЕЛИ",
        canonical: "WEEKNUM",
        languages: &["ru"],
    },
    // MS: excel/functions/isoweeknum-function
    LocalizedFunctionAlias {
        localized: "НОМНЕДЕЛИ.ISO",
        canonical: "ISOWEEKNUM",
        languages: &["ru"],
    },
    // MS: excel/functions/norm-inv-function
    LocalizedFunctionAlias {
        localized: "НОРМ.ОБР",
        canonical: "NORM.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/norm-dist-function
    LocalizedFunctionAlias {
        localized: "НОРМ.РАСП",
        canonical: "NORM.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/norm-s-inv-function
    LocalizedFunctionAlias {
        localized: "НОРМ.СТ.ОБР",
        canonical: "NORM.S.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/norm-s-dist-function
    LocalizedFunctionAlias {
        localized: "НОРМ.СТ.РАСП",
        canonical: "NORM.S.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/standardize-function
    LocalizedFunctionAlias {
        localized: "НОРМАЛИЗАЦИЯ",
        canonical: "STANDARDIZE",
        languages: &["ru"],
    },
    // MS: excel/functions/norminv-function
    LocalizedFunctionAlias {
        localized: "НОРМОБР",
        canonical: "NORMINV",
        languages: &["ru"],
    },
    // MS: excel/functions/normdist-function
    LocalizedFunctionAlias {
        localized: "НОРМРАСП",
        canonical: "NORMDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/normsinv-function
    LocalizedFunctionAlias {
        localized: "НОРМСТОБР",
        canonical: "NORMSINV",
        languages: &["ru"],
    },
    // MS: excel/functions/normsdist-function
    LocalizedFunctionAlias {
        localized: "НОРМСТРАСП",
        canonical: "NORMSDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/areas-function
    LocalizedFunctionAlias {
        localized: "ОБЛАСТИ",
        canonical: "AREAS",
        languages: &["ru"],
    },
    // MS: excel/functions/cumprinc-function
    LocalizedFunctionAlias {
        localized: "ОБЩДОХОД",
        canonical: "CUMPRINC",
        languages: &["ru"],
    },
    // MS: excel/functions/cumipmt-function
    LocalizedFunctionAlias {
        localized: "ОБЩПЛАТ",
        canonical: "CUMIPMT",
        languages: &["ru"],
    },
    // MS: excel/functions/textjoin-function
    LocalizedFunctionAlias {
        localized: "ОБЪЕДИНИТЬ",
        canonical: "TEXTJOIN",
        languages: &["ru"],
    },
    // MS: excel/functions/ceiling-function
    LocalizedFunctionAlias {
        localized: "ОКРВВЕРХ",
        canonical: "CEILING",
        languages: &["ru"],
    },
    // MS: excel/functions/ceiling-math-function
    LocalizedFunctionAlias {
        localized: "ОКРВВЕРХ.МАТ",
        canonical: "CEILING.MATH",
        languages: &["ru"],
    },
    // MS: excel/functions/ceiling-precise-function
    LocalizedFunctionAlias {
        localized: "ОКРВВЕРХ.ТОЧН",
        canonical: "CEILING.PRECISE",
        languages: &["ru"],
    },
    // MS: excel/functions/floor-function
    LocalizedFunctionAlias {
        localized: "ОКРВНИЗ",
        canonical: "FLOOR",
        languages: &["ru"],
    },
    // MS: excel/functions/floor-math-function
    LocalizedFunctionAlias {
        localized: "ОКРВНИЗ.МАТ",
        canonical: "FLOOR.MATH",
        languages: &["ru"],
    },
    // MS: excel/functions/floor-precise-function
    LocalizedFunctionAlias {
        localized: "ОКРВНИЗ.ТОЧН",
        canonical: "FLOOR.PRECISE",
        languages: &["ru"],
    },
    // MS: excel/functions/round-function
    LocalizedFunctionAlias {
        localized: "ОКРУГЛ",
        canonical: "ROUND",
        languages: &["ru"],
    },
    // MS: excel/functions/roundup-function
    LocalizedFunctionAlias {
        localized: "ОКРУГЛВВЕРХ",
        canonical: "ROUNDUP",
        languages: &["ru"],
    },
    // MS: excel/functions/rounddown-function
    LocalizedFunctionAlias {
        localized: "ОКРУГЛВНИЗ",
        canonical: "ROUNDDOWN",
        languages: &["ru"],
    },
    // MS: excel/functions/mround-function
    LocalizedFunctionAlias {
        localized: "ОКРУГЛТ",
        canonical: "MROUND",
        languages: &["ru"],
    },
    // MS: excel/functions/base-function
    LocalizedFunctionAlias {
        localized: "ОСНОВАНИЕ",
        canonical: "BASE",
        languages: &["ru"],
    },
    // MS: excel/functions/ppmt-function
    LocalizedFunctionAlias {
        localized: "ОСПЛТ",
        canonical: "PPMT",
        languages: &["ru"],
    },
    // MS: excel/functions/mod-function
    LocalizedFunctionAlias {
        localized: "ОСТАТ",
        canonical: "MOD",
        languages: &["ru"],
    },
    // MS: excel/functions/trunc-function
    LocalizedFunctionAlias {
        localized: "ОТБР",
        canonical: "TRUNC",
        languages: &["ru"],
    },
    // MS: excel/functions/negbinom-dist-function
    LocalizedFunctionAlias {
        localized: "ОТРБИНОМ.РАСП",
        canonical: "NEGBINOM.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/negbinomdist-function
    LocalizedFunctionAlias {
        localized: "ОТРБИНОМРАСП",
        canonical: "NEGBINOMDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/intercept-function
    LocalizedFunctionAlias {
        localized: "ОТРЕЗОК",
        canonical: "INTERCEPT",
        languages: &["ru"],
    },
    // MS: excel/functions/pduration-function
    LocalizedFunctionAlias {
        localized: "ПДЛИТ",
        canonical: "PDURATION",
        languages: &["ru"],
    },
    // MS: excel/functions/switch-function
    LocalizedFunctionAlias {
        localized: "ПЕРЕКЛЮЧ",
        canonical: "SWITCH",
        languages: &["ru"],
    },
    // MS: excel/functions/permut-function
    LocalizedFunctionAlias {
        localized: "ПЕРЕСТ",
        canonical: "PERMUT",
        languages: &["ru"],
    },
    // MS: excel/functions/permutationa-function
    LocalizedFunctionAlias {
        localized: "ПЕРЕСТА",
        canonical: "PERMUTATIONA",
        languages: &["ru"],
    },
    // MS: excel/functions/percentile-function
    LocalizedFunctionAlias {
        localized: "ПЕРСЕНТИЛЬ",
        canonical: "PERCENTILE",
        languages: &["ru"],
    },
    // MS: excel/functions/clean-function
    LocalizedFunctionAlias {
        localized: "ПЕЧСИМВ",
        canonical: "CLEAN",
        languages: &["ru"],
    },
    // MS: excel/functions/pi-function
    LocalizedFunctionAlias {
        localized: "ПИ",
        canonical: "PI",
        languages: &["ru"],
    },
    // MS: excel/functions/pearson-function
    LocalizedFunctionAlias {
        localized: "ПИРСОН",
        canonical: "PEARSON",
        languages: &["ru"],
    },
    // MS: excel/functions/pmt-function
    LocalizedFunctionAlias {
        localized: "ПЛТ",
        canonical: "PMT",
        languages: &["ru"],
    },
    // MS: excel/functions/rept-function
    LocalizedFunctionAlias {
        localized: "ПОВТОР",
        canonical: "REPT",
        languages: &["ru"],
    },
    // MS: excel/functions/substitute-function
    LocalizedFunctionAlias {
        localized: "ПОДСТАВИТЬ",
        canonical: "SUBSTITUTE",
        languages: &["ru"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "ПОИСК",
        canonical: "SEARCH",
        languages: &["ru"],
    },
    // MS: excel/functions/search-function
    LocalizedFunctionAlias {
        localized: "ПОИСКБ",
        canonical: "SEARCHB",
        languages: &["ru"],
    },
    // MS: excel/functions/match-function
    LocalizedFunctionAlias {
        localized: "ПОИСКПОЗ",
        canonical: "MATCH",
        languages: &["ru"],
    },
    // MS: excel/functions/xmatch-function
    LocalizedFunctionAlias {
        localized: "ПОИСКПОЗXКНОПКА",
        canonical: "XMATCH",
        languages: &["ru"],
    },
    // MS: excel/functions/received-function
    LocalizedFunctionAlias {
        localized: "ПОЛУЧЕНО",
        canonical: "RECEIVED",
        languages: &["ru"],
    },
    // MS: excel/functions/getpivotdata-function
    LocalizedFunctionAlias {
        localized: "ПОЛУЧИТЬ.ДАННЫЕ.СВОДНОЙ.ТАБЛИЦЫ",
        canonical: "GETPIVOTDATA",
        languages: &["ru"],
    },
    // MS: excel/functions/gestep-function
    LocalizedFunctionAlias {
        localized: "ПОРОГ",
        canonical: "GESTEP",
        languages: &["ru"],
    },
    // MS: excel/functions/tocol-function
    LocalizedFunctionAlias {
        localized: "ПОСТОЛБЦ",
        canonical: "TOCOL",
        languages: &["ru"],
    },
    // MS: excel/functions/torow-function
    LocalizedFunctionAlias {
        localized: "ПОСТРОК",
        canonical: "TOROW",
        languages: &["ru"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "ПРАВБ",
        canonical: "RIGHTB",
        languages: &["ru"],
    },
    // MS: excel/functions/right-function
    LocalizedFunctionAlias {
        localized: "ПРАВСИМВ",
        canonical: "RIGHT",
        languages: &["ru"],
    },
    // MS: excel/functions/convert-function
    LocalizedFunctionAlias {
        localized: "ПРЕОБР",
        canonical: "CONVERT",
        languages: &["ru"],
    },
    // MS: excel/functions/product-function
    LocalizedFunctionAlias {
        localized: "ПРОИЗВЕД",
        canonical: "PRODUCT",
        languages: &["ru"],
    },
    // MS: excel/functions/subtotal-function
    LocalizedFunctionAlias {
        localized: "ПРОМЕЖУТОЧНЫЕ.ИТОГИ",
        canonical: "SUBTOTAL",
        languages: &["ru"],
    },
    // MS: excel/functions/upper-function
    LocalizedFunctionAlias {
        localized: "ПРОПИСН",
        canonical: "UPPER",
        languages: &["ru"],
    },
    // MS: excel/functions/proper-function
    LocalizedFunctionAlias {
        localized: "ПРОПНАЧ",
        canonical: "PROPER",
        languages: &["ru"],
    },
    // MS: excel/functions/lookup-function
    LocalizedFunctionAlias {
        localized: "ПРОСМОТР",
        canonical: "LOOKUP",
        languages: &["ru"],
    },
    // MS: excel/functions/percentile-inc-function
    LocalizedFunctionAlias {
        localized: "ПРОЦЕНТИЛЬ.ВКЛ",
        canonical: "PERCENTILE.INC",
        languages: &["ru"],
    },
    // MS: excel/functions/percentile-exc-function
    LocalizedFunctionAlias {
        localized: "ПРОЦЕНТИЛЬ.ИСКЛ",
        canonical: "PERCENTILE.EXC",
        languages: &["ru"],
    },
    // MS: excel/functions/percentrank-function
    LocalizedFunctionAlias {
        localized: "ПРОЦЕНТРАНГ",
        canonical: "PERCENTRANK",
        languages: &["ru"],
    },
    // MS: excel/functions/percentrank-inc-function
    LocalizedFunctionAlias {
        localized: "ПРОЦЕНТРАНГ.ВКЛ",
        canonical: "PERCENTRANK.INC",
        languages: &["ru"],
    },
    // MS: excel/functions/percentrank-exc-function
    LocalizedFunctionAlias {
        localized: "ПРОЦЕНТРАНГ.ИСКЛ",
        canonical: "PERCENTRANK.EXC",
        languages: &["ru"],
    },
    // MS: excel/functions/ispmt-function
    LocalizedFunctionAlias {
        localized: "ПРОЦПЛАТ",
        canonical: "ISPMT",
        languages: &["ru"],
    },
    // MS: excel/functions/ipmt-function
    LocalizedFunctionAlias {
        localized: "ПРПЛТ",
        canonical: "IPMT",
        languages: &["ru"],
    },
    // MS: excel/functions/pv-function
    LocalizedFunctionAlias {
        localized: "ПС",
        canonical: "PV",
        languages: &["ru"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "ПСТР",
        canonical: "MID",
        languages: &["ru"],
    },
    // MS: excel/functions/mid-function
    LocalizedFunctionAlias {
        localized: "ПСТРБ",
        canonical: "MIDB",
        languages: &["ru"],
    },
    // MS: excel/functions/poisson-function
    LocalizedFunctionAlias {
        localized: "ПУАССОН",
        canonical: "POISSON",
        languages: &["ru"],
    },
    // MS: excel/functions/poisson-dist-function
    LocalizedFunctionAlias {
        localized: "ПУАССОН.РАСП",
        canonical: "POISSON.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/vdb-function
    LocalizedFunctionAlias {
        localized: "ПУО",
        canonical: "VDB",
        languages: &["ru"],
    },
    // MS: excel/functions/workday-function
    LocalizedFunctionAlias {
        localized: "РАБДЕНЬ",
        canonical: "WORKDAY",
        languages: &["ru"],
    },
    // MS: excel/functions/workday-intl-function
    LocalizedFunctionAlias {
        localized: "РАБДЕНЬ.МЕЖД",
        canonical: "WORKDAY.INTL",
        languages: &["ru"],
    },
    // MS: excel/functions/tbilleq-function
    LocalizedFunctionAlias {
        localized: "РАВНОКЧЕК",
        canonical: "TBILLEQ",
        languages: &["ru"],
    },
    // MS: excel/functions/radians-function
    LocalizedFunctionAlias {
        localized: "РАДИАНЫ",
        canonical: "RADIANS",
        languages: &["ru"],
    },
    // MS: excel/functions/datedif-function
    LocalizedFunctionAlias {
        localized: "РАЗНДАТ",
        canonical: "DATEDIF",
        languages: &["ru"],
    },
    // MS: excel/functions/rank-function
    LocalizedFunctionAlias {
        localized: "РАНГ",
        canonical: "RANK",
        languages: &["ru"],
    },
    // MS: excel/functions/rank-eq-function
    LocalizedFunctionAlias {
        localized: "РАНГ.РВ",
        canonical: "RANK.EQ",
        languages: &["ru"],
    },
    // MS: excel/functions/rank-avg-function
    LocalizedFunctionAlias {
        localized: "РАНГ.СР",
        canonical: "RANK.AVG",
        languages: &["ru"],
    },
    // MS: excel/functions/roman-function
    LocalizedFunctionAlias {
        localized: "РИМСКОЕ",
        canonical: "ROMAN",
        languages: &["ru"],
    },
    // MS: excel/functions/growth-function
    LocalizedFunctionAlias {
        localized: "РОСТ",
        canonical: "GROWTH",
        languages: &["ru"],
    },
    // MS: excel/functions/dollar-function
    LocalizedFunctionAlias {
        localized: "РУБЛЬ",
        canonical: "DOLLAR",
        languages: &["ru"],
    },
    // MS: excel/functions/dollarde-function
    LocalizedFunctionAlias {
        localized: "РУБЛЬ.ДЕС",
        canonical: "DOLLARDE",
        languages: &["ru"],
    },
    // MS: excel/functions/dollarfr-function
    LocalizedFunctionAlias {
        localized: "РУБЛЬ.ДРОБЬ",
        canonical: "DOLLARFR",
        languages: &["ru"],
    },
    // MS: excel/functions/seriessum-function
    LocalizedFunctionAlias {
        localized: "РЯД.СУММ",
        canonical: "SERIESSUM",
        languages: &["ru"],
    },
    // MS: excel/functions/today-function
    LocalizedFunctionAlias {
        localized: "СЕГОДНЯ",
        canonical: "TODAY",
        languages: &["ru"],
    },
    // MS: excel/functions/second-function
    LocalizedFunctionAlias {
        localized: "СЕКУНДЫ",
        canonical: "SECOND",
        languages: &["ru"],
    },
    // MS: excel/functions/trim-function
    LocalizedFunctionAlias {
        localized: "СЖПРОБЕЛЫ",
        canonical: "TRIM",
        languages: &["ru"],
    },
    // MS: excel/functions/char-function
    LocalizedFunctionAlias {
        localized: "СИМВОЛ",
        canonical: "CHAR",
        languages: &["ru"],
    },
    // MS: excel/functions/disc-function
    LocalizedFunctionAlias {
        localized: "СКИДКА",
        canonical: "DISC",
        languages: &["ru"],
    },
    // MS: excel/functions/skew-function
    LocalizedFunctionAlias {
        localized: "СКОС",
        canonical: "SKEW",
        languages: &["ru"],
    },
    // MS: excel/functions/skew-p-function
    LocalizedFunctionAlias {
        localized: "СКОС.Г",
        canonical: "SKEW.P",
        languages: &["ru"],
    },
    // MS: excel/functions/randarray-function
    LocalizedFunctionAlias {
        localized: "СЛУЧМАССИВКНОПКА",
        canonical: "RANDARRAY",
        languages: &["ru"],
    },
    // MS: excel/functions/randbetween-function
    LocalizedFunctionAlias {
        localized: "СЛУЧМЕЖДУ",
        canonical: "RANDBETWEEN",
        languages: &["ru"],
    },
    // MS: excel/functions/rand-function
    LocalizedFunctionAlias {
        localized: "СЛЧИС",
        canonical: "RAND",
        languages: &["ru"],
    },
    // MS: excel/functions/offset-function
    LocalizedFunctionAlias {
        localized: "СМЕЩ",
        canonical: "OFFSET",
        languages: &["ru"],
    },
    // MS: excel/functions/exact-function
    LocalizedFunctionAlias {
        localized: "СОВПАД",
        canonical: "EXACT",
        languages: &["ru"],
    },
    // MS: excel/functions/sort-function
    LocalizedFunctionAlias {
        localized: "СОРТ",
        canonical: "SORT",
        languages: &["ru"],
    },
    // MS: excel/functions/sortby-function
    LocalizedFunctionAlias {
        localized: "СОРТПОКНОПКА",
        canonical: "SORTBY",
        languages: &["ru"],
    },
    // MS: excel/functions/harmean-function
    LocalizedFunctionAlias {
        localized: "СРГАРМ",
        canonical: "HARMEAN",
        languages: &["ru"],
    },
    // MS: excel/functions/geomean-function
    LocalizedFunctionAlias {
        localized: "СРГЕОМ",
        canonical: "GEOMEAN",
        languages: &["ru"],
    },
    // MS: excel/functions/average-function
    LocalizedFunctionAlias {
        localized: "СРЗНАЧ",
        canonical: "AVERAGE",
        languages: &["ru"],
    },
    // MS: excel/functions/averagea-function
    LocalizedFunctionAlias {
        localized: "СРЗНАЧА",
        canonical: "AVERAGEA",
        languages: &["ru"],
    },
    // MS: excel/functions/averageif-function
    LocalizedFunctionAlias {
        localized: "СРЗНАЧЕСЛИ",
        canonical: "AVERAGEIF",
        languages: &["ru"],
    },
    // MS: excel/functions/averageifs-function
    LocalizedFunctionAlias {
        localized: "СРЗНАЧЕСЛИМН",
        canonical: "AVERAGEIFS",
        languages: &["ru"],
    },
    // MS: excel/functions/avedev-function
    LocalizedFunctionAlias {
        localized: "СРОТКЛ",
        canonical: "AVEDEV",
        languages: &["ru"],
    },
    // MS: excel/functions/rate-function
    LocalizedFunctionAlias {
        localized: "СТАВКА",
        canonical: "RATE",
        languages: &["ru"],
    },
    // MS: excel/functions/stdev-function
    LocalizedFunctionAlias {
        localized: "СТАНДОТКЛОН",
        canonical: "STDEV",
        languages: &["ru"],
    },
    // MS: excel/functions/stdev-s-function
    LocalizedFunctionAlias {
        localized: "СТАНДОТКЛОН.В",
        canonical: "STDEV.S",
        languages: &["ru"],
    },
    // MS: excel/functions/stdev-p-function
    LocalizedFunctionAlias {
        localized: "СТАНДОТКЛОН.Г",
        canonical: "STDEV.P",
        languages: &["ru"],
    },
    // MS: excel/functions/stdeva-function
    LocalizedFunctionAlias {
        localized: "СТАНДОТКЛОНА",
        canonical: "STDEVA",
        languages: &["ru"],
    },
    // MS: excel/functions/stdevp-function
    LocalizedFunctionAlias {
        localized: "СТАНДОТКЛОНП",
        canonical: "STDEVP",
        languages: &["ru"],
    },
    // MS: excel/functions/stdevpa-function
    LocalizedFunctionAlias {
        localized: "СТАНДОТКЛОНПА",
        canonical: "STDEVPA",
        languages: &["ru"],
    },
    // MS: excel/functions/power-function
    LocalizedFunctionAlias {
        localized: "СТЕПЕНЬ",
        canonical: "POWER",
        languages: &["ru"],
    },
    // MS: excel/functions/column-function
    LocalizedFunctionAlias {
        localized: "СТОЛБЕЦ",
        canonical: "COLUMN",
        languages: &["ru"],
    },
    // MS: excel/functions/steyx-function
    LocalizedFunctionAlias {
        localized: "СТОШYX",
        canonical: "STEYX",
        languages: &["ru"],
    },
    // MS: excel/functions/row-function
    LocalizedFunctionAlias {
        localized: "СТРОКА",
        canonical: "ROW",
        languages: &["ru"],
    },
    // MS: excel/functions/lower-function
    LocalizedFunctionAlias {
        localized: "СТРОЧН",
        canonical: "LOWER",
        languages: &["ru"],
    },
    // MS: excel/functions/t-inv-function
    LocalizedFunctionAlias {
        localized: "СТЬЮДЕНТ.ОБР",
        canonical: "T.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/t-inv-2t-function
    LocalizedFunctionAlias {
        localized: "СТЬЮДЕНТ.ОБР.2Х",
        canonical: "T.INV.2T",
        languages: &["ru"],
    },
    // MS: excel/functions/t-dist-2t-function
    LocalizedFunctionAlias {
        localized: "СТЬЮДЕНТ.РАСП.2Х",
        canonical: "T.DIST.2T",
        languages: &["ru"],
    },
    // MS: excel/functions/t-dist-rt-function
    LocalizedFunctionAlias {
        localized: "СТЬЮДЕНТ.РАСП.ПХ",
        canonical: "T.DIST.RT",
        languages: &["ru"],
    },
    // MS: excel/functions/t-test-function
    LocalizedFunctionAlias {
        localized: "СТЬЮДЕНТ.ТЕСТ",
        canonical: "T.TEST",
        languages: &["ru"],
    },
    // MS: excel/functions/tdist-function
    LocalizedFunctionAlias {
        localized: "СТЬЮДРАСП",
        canonical: "TDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/tinv-function
    LocalizedFunctionAlias {
        localized: "СТЬЮДРАСПОБР",
        canonical: "TINV",
        languages: &["ru"],
    },
    // MS: excel/functions/sum-function
    LocalizedFunctionAlias {
        localized: "СУММ",
        canonical: "SUM",
        languages: &["ru"],
    },
    // MS: excel/functions/sumif-function
    LocalizedFunctionAlias {
        localized: "СУММЕСЛИ",
        canonical: "SUMIF",
        languages: &["ru"],
    },
    // MS: excel/functions/sumifs-function
    LocalizedFunctionAlias {
        localized: "СУММЕСЛИМН",
        canonical: "SUMIFS",
        languages: &["ru"],
    },
    // MS: excel/functions/sumsq-function
    LocalizedFunctionAlias {
        localized: "СУММКВ",
        canonical: "SUMSQ",
        languages: &["ru"],
    },
    // MS: excel/functions/sumxmy2-function
    LocalizedFunctionAlias {
        localized: "СУММКВРАЗН",
        canonical: "SUMXMY2",
        languages: &["ru"],
    },
    // MS: excel/functions/sumproduct-function
    LocalizedFunctionAlias {
        localized: "СУММПРОИЗВ",
        canonical: "SUMPRODUCT",
        languages: &["ru"],
    },
    // MS: excel/functions/sumx2my2-function
    LocalizedFunctionAlias {
        localized: "СУММРАЗНКВ",
        canonical: "SUMX2MY2",
        languages: &["ru"],
    },
    // MS: excel/functions/sumx2py2-function
    LocalizedFunctionAlias {
        localized: "СУММСУММКВ",
        canonical: "SUMX2PY2",
        languages: &["ru"],
    },
    // MS: excel/functions/concat-function
    LocalizedFunctionAlias {
        localized: "СЦЕП",
        canonical: "CONCAT",
        languages: &["ru"],
    },
    // MS: excel/functions/concatenate-function
    LocalizedFunctionAlias {
        localized: "СЦЕПИТЬ",
        canonical: "CONCATENATE",
        languages: &["ru"],
    },
    // MS: excel/functions/count-function
    LocalizedFunctionAlias {
        localized: "СЧЁТ",
        canonical: "COUNT",
        languages: &["ru"],
    },
    // MS: excel/functions/countifs-function
    LocalizedFunctionAlias {
        localized: "СЧЁТЕСЛИМН",
        canonical: "COUNTIFS",
        languages: &["ru"],
    },
    // MS: excel/functions/counta-function
    LocalizedFunctionAlias {
        localized: "СЧЁТЗ",
        canonical: "COUNTA",
        languages: &["ru"],
    },
    // MS: excel/functions/t-function
    LocalizedFunctionAlias {
        localized: "Т",
        canonical: "T",
        languages: &["ru"],
    },
    // MS: excel/functions/now-function
    LocalizedFunctionAlias {
        localized: "ТДАТА",
        canonical: "NOW",
        languages: &["ru"],
    },
    // MS: excel/functions/text-function
    LocalizedFunctionAlias {
        localized: "ТЕКСТ",
        canonical: "TEXT",
        languages: &["ru"],
    },
    // MS: excel/functions/textbefore-function
    LocalizedFunctionAlias {
        localized: "ТЕКСТДО",
        canonical: "TEXTBEFORE",
        languages: &["ru"],
    },
    // MS: excel/functions/textafter-function
    LocalizedFunctionAlias {
        localized: "ТЕКСТПОСЛЕ",
        canonical: "TEXTAFTER",
        languages: &["ru"],
    },
    // MS: excel/functions/textsplit-function
    LocalizedFunctionAlias {
        localized: "ТЕКСТРАЗД",
        canonical: "TEXTSPLIT",
        languages: &["ru"],
    },
    // MS: excel/functions/trend-function
    LocalizedFunctionAlias {
        localized: "ТЕНДЕНЦИЯ",
        canonical: "TREND",
        languages: &["ru"],
    },
    // MS: excel/functions/type-function
    LocalizedFunctionAlias {
        localized: "ТИП",
        canonical: "TYPE",
        languages: &["ru"],
    },
    // MS: excel/functions/error-type-function
    LocalizedFunctionAlias {
        localized: "ТИП.ОШИБКИ",
        canonical: "ERROR.TYPE",
        languages: &["ru"],
    },
    // MS: excel/functions/transpose-function
    LocalizedFunctionAlias {
        localized: "ТРАНСП",
        canonical: "TRANSPOSE",
        languages: &["ru"],
    },
    // MS: excel/functions/ttest-function
    LocalizedFunctionAlias {
        localized: "ТТЕСТ",
        canonical: "TTEST",
        languages: &["ru"],
    },
    // MS: excel/functions/trimmean-function
    LocalizedFunctionAlias {
        localized: "УРЕЗСРЕДНЕЕ",
        canonical: "TRIMMEAN",
        languages: &["ru"],
    },
    // MS: excel/functions/ifs-function
    LocalizedFunctionAlias {
        localized: "УСЛОВИЯ",
        canonical: "IFS",
        languages: &["ru"],
    },
    // MS: excel/functions/formulatext-function
    LocalizedFunctionAlias {
        localized: "Ф.ТЕКСТ",
        canonical: "FORMULATEXT",
        languages: &["ru"],
    },
    // MS: excel/functions/fact-function
    LocalizedFunctionAlias {
        localized: "ФАКТР",
        canonical: "FACT",
        languages: &["ru"],
    },
    // MS: excel/functions/phi-function
    LocalizedFunctionAlias {
        localized: "ФИ",
        canonical: "PHI",
        languages: &["ru"],
    },
    // MS: excel/functions/fixed-function
    LocalizedFunctionAlias {
        localized: "ФИКСИРОВАННЫЙ",
        canonical: "FIXED",
        languages: &["ru"],
    },
    // MS: excel/functions/filterxml-function
    LocalizedFunctionAlias {
        localized: "ФИЛЬТР.XML",
        canonical: "FILTERXML",
        languages: &["ru"],
    },
    // MS: excel/functions/fisher-function
    LocalizedFunctionAlias {
        localized: "ФИШЕР",
        canonical: "FISHER",
        languages: &["ru"],
    },
    // MS: excel/functions/fisherinv-function
    LocalizedFunctionAlias {
        localized: "ФИШЕРОБР",
        canonical: "FISHERINV",
        languages: &["ru"],
    },
    // MS: excel/functions/erf-function
    LocalizedFunctionAlias {
        localized: "ФОШ",
        canonical: "ERF",
        languages: &["ru"],
    },
    // MS: excel/functions/erf-precise-function
    LocalizedFunctionAlias {
        localized: "ФОШ.ТОЧН",
        canonical: "ERF.PRECISE",
        languages: &["ru"],
    },
    // MS: excel/functions/ftest-function
    LocalizedFunctionAlias {
        localized: "ФТЕСТ",
        canonical: "FTEST",
        languages: &["ru"],
    },
    // MS: excel/functions/db-function
    LocalizedFunctionAlias {
        localized: "ФУО",
        canonical: "DB",
        languages: &["ru"],
    },
    // MS: excel/functions/chisq-inv-function
    LocalizedFunctionAlias {
        localized: "ХИ2.ОБР",
        canonical: "CHISQ.INV",
        languages: &["ru"],
    },
    // MS: excel/functions/chisq-inv-rt-function
    LocalizedFunctionAlias {
        localized: "ХИ2.ОБР.ПХ",
        canonical: "CHISQ.INV.RT",
        languages: &["ru"],
    },
    // MS: excel/functions/chisq-dist-function
    LocalizedFunctionAlias {
        localized: "ХИ2.РАСП",
        canonical: "CHISQ.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/chisq-dist-rt-function
    LocalizedFunctionAlias {
        localized: "ХИ2.РАСП.ПХ",
        canonical: "CHISQ.DIST.RT",
        languages: &["ru"],
    },
    // MS: excel/functions/chisq-test-function
    LocalizedFunctionAlias {
        localized: "ХИ2.ТЕСТ",
        canonical: "CHISQ.TEST",
        languages: &["ru"],
    },
    // MS: excel/functions/chiinv-function
    LocalizedFunctionAlias {
        localized: "ХИ2ОБР",
        canonical: "CHIINV",
        languages: &["ru"],
    },
    // MS: excel/functions/chidist-function
    LocalizedFunctionAlias {
        localized: "ХИ2РАСП",
        canonical: "CHIDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/chitest-function
    LocalizedFunctionAlias {
        localized: "ХИ2ТЕСТ",
        canonical: "CHITEST",
        languages: &["ru"],
    },
    // MS: excel/functions/int-function
    LocalizedFunctionAlias {
        localized: "ЦЕЛОЕ",
        canonical: "INT",
        languages: &["ru"],
    },
    // MS: excel/functions/price-function
    LocalizedFunctionAlias {
        localized: "ЦЕНА",
        canonical: "PRICE",
        languages: &["ru"],
    },
    // MS: excel/functions/tbillprice-function
    LocalizedFunctionAlias {
        localized: "ЦЕНАКЧЕК",
        canonical: "TBILLPRICE",
        languages: &["ru"],
    },
    // MS: excel/functions/oddfprice-function
    LocalizedFunctionAlias {
        localized: "ЦЕНАПЕРВНЕРЕГ",
        canonical: "ODDFPRICE",
        languages: &["ru"],
    },
    // MS: excel/functions/pricemat-function
    LocalizedFunctionAlias {
        localized: "ЦЕНАПОГАШ",
        canonical: "PRICEMAT",
        languages: &["ru"],
    },
    // MS: excel/functions/oddlprice-function
    LocalizedFunctionAlias {
        localized: "ЦЕНАПОСЛНЕРЕГ",
        canonical: "ODDLPRICE",
        languages: &["ru"],
    },
    // MS: excel/functions/pricedisc-function
    LocalizedFunctionAlias {
        localized: "ЦЕНАСКИДКА",
        canonical: "PRICEDISC",
        languages: &["ru"],
    },
    // MS: excel/functions/n-function
    LocalizedFunctionAlias {
        localized: "Ч",
        canonical: "N",
        languages: &["ru"],
    },
    // MS: excel/functions/even-function
    LocalizedFunctionAlias {
        localized: "ЧЁТН",
        canonical: "EVEN",
        languages: &["ru"],
    },
    // MS: excel/functions/hour-function
    LocalizedFunctionAlias {
        localized: "ЧАС",
        canonical: "HOUR",
        languages: &["ru"],
    },
    // MS: excel/functions/quotient-function
    LocalizedFunctionAlias {
        localized: "ЧАСТНОЕ",
        canonical: "QUOTIENT",
        languages: &["ru"],
    },
    // MS: excel/functions/frequency-function
    LocalizedFunctionAlias {
        localized: "ЧАСТОТА",
        canonical: "FREQUENCY",
        languages: &["ru"],
    },
    // MS: excel/functions/numbervalue-function
    LocalizedFunctionAlias {
        localized: "ЧЗНАЧ",
        canonical: "NUMBERVALUE",
        languages: &["ru"],
    },
    // MS: excel/functions/combin-function
    LocalizedFunctionAlias {
        localized: "ЧИСЛКОМБ",
        canonical: "COMBIN",
        languages: &["ru"],
    },
    // MS: excel/functions/combina-function
    LocalizedFunctionAlias {
        localized: "ЧИСЛКОМБА",
        canonical: "COMBINA",
        languages: &["ru"],
    },
    // MS: excel/functions/coupnum-function
    LocalizedFunctionAlias {
        localized: "ЧИСЛКУПОН",
        canonical: "COUPNUM",
        languages: &["ru"],
    },
    // MS: excel/functions/columns-function
    LocalizedFunctionAlias {
        localized: "ЧИСЛСТОЛБ",
        canonical: "COLUMNS",
        languages: &["ru"],
    },
    // MS: excel/functions/xirr-function
    LocalizedFunctionAlias {
        localized: "ЧИСТВНДОХ",
        canonical: "XIRR",
        languages: &["ru"],
    },
    // MS: excel/functions/xnpv-function
    LocalizedFunctionAlias {
        localized: "ЧИСТНЗ",
        canonical: "XNPV",
        languages: &["ru"],
    },
    // MS: excel/functions/networkdays-function
    LocalizedFunctionAlias {
        localized: "ЧИСТРАБДНИ",
        canonical: "NETWORKDAYS",
        languages: &["ru"],
    },
    // MS: excel/functions/networkdays-intl-function
    LocalizedFunctionAlias {
        localized: "ЧИСТРАБДНИ.МЕЖД",
        canonical: "NETWORKDAYS.INTL",
        languages: &["ru"],
    },
    // MS: excel/functions/npv-function
    LocalizedFunctionAlias {
        localized: "ЧПС",
        canonical: "NPV",
        languages: &["ru"],
    },
    // MS: excel/functions/rows-function
    LocalizedFunctionAlias {
        localized: "ЧСТРОК",
        canonical: "ROWS",
        languages: &["ru"],
    },
    // MS: excel/functions/hex2oct-function
    LocalizedFunctionAlias {
        localized: "ШЕСТН.В.ВОСЬМ",
        canonical: "HEX2OCT",
        languages: &["ru"],
    },
    // MS: excel/functions/hex2bin-function
    LocalizedFunctionAlias {
        localized: "ШЕСТН.В.ДВ",
        canonical: "HEX2BIN",
        languages: &["ru"],
    },
    // MS: excel/functions/hex2dec-function
    LocalizedFunctionAlias {
        localized: "ШЕСТН.В.ДЕС",
        canonical: "HEX2DEC",
        languages: &["ru"],
    },
    // MS: excel/functions/rri-function
    LocalizedFunctionAlias {
        localized: "ЭКВ.СТАВКА",
        canonical: "RRI",
        languages: &["ru"],
    },
    // MS: excel/functions/expon-dist-function
    LocalizedFunctionAlias {
        localized: "ЭКСП.РАСП",
        canonical: "EXPON.DIST",
        languages: &["ru"],
    },
    // MS: excel/functions/expondist-function
    LocalizedFunctionAlias {
        localized: "ЭКСПРАСП",
        canonical: "EXPONDIST",
        languages: &["ru"],
    },
    // MS: excel/functions/kurt-function
    LocalizedFunctionAlias {
        localized: "ЭКСЦЕСС",
        canonical: "KURT",
        languages: &["ru"],
    },
    // MS: excel/functions/effect-function
    LocalizedFunctionAlias {
        localized: "ЭФФЕКТ",
        canonical: "EFFECT",
        languages: &["ru"],
    },
    // MS: excel/functions/unichar-function
    LocalizedFunctionAlias {
        localized: "ЮНИСИМВ",
        canonical: "UNICHAR",
        languages: &["ru"],
    },
    // MS: excel/functions/cell-function
    LocalizedFunctionAlias {
        localized: "ЯЧЕЙКА",
        canonical: "CELL",
        languages: &["ru"],
    },
];
