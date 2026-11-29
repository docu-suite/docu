use crate::semantics_model::FunctionSpec;

pub(crate) const FUNCTION_SPECS: &[FunctionSpec] = &[
    FunctionSpec {
        name: "ABS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ABSREF",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ACCRINT",
        min_args: 4,
        max_args: Some(8),
    },
    FunctionSpec {
        name: "ACCRINTM",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "ACOS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ACOSH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ASIN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ASINH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ATAN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ATANH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "BAHTTEXT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "CLEAN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "COS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "COSH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ACTIVE.CELL",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "ACTIVE.CELL.FONT",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "ACTIVATE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ACTIVATE.NEXT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ADDIN.MANAGER",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ADD.MENU",
        min_args: 0,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "ADD.COMMAND",
        min_args: 0,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "ADD.LIST.ITEM",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ADDRESS",
        min_args: 2,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "AMORDEGRC",
        min_args: 7,
        max_args: Some(7),
    },
    FunctionSpec {
        name: "AMORLINC",
        min_args: 7,
        max_args: Some(7),
    },
    FunctionSpec {
        name: "ALIGNMENT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ALERT",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "AND",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "ASC",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ASSIGN.TO.OBJECT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "APP.ACTIVATE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "APP.MAXIMIZE",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "APP.TITLE",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ARABIC",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ARGUMENT",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "AREAS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "AVERAGE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "AVERAGEA",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "AVERAGEIF",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "AVERAGEIFS",
        min_args: 3,
        max_args: Some(129),
    },
    FunctionSpec {
        name: "BETADIST",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "BETAINV",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "BESSELI",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "BESSELJ",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "BESSELK",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "BESSELY",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "BINOMDIST",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "BORDER",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "BEEP",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "BREAK",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "CALCULATE.NOW",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "BRING.TO.FRONT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "CANCEL.KEY",
        min_args: 0,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "CANCEL.COPY",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "CALCULATE.DOCUMENT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "CALL",
        min_args: 3,
        max_args: None,
    },
    FunctionSpec {
        name: "CALLER",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "CEILING.PRECISE",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "CHAR",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "CELL",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "CHECK.COMMAND",
        min_args: 0,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "CHIDIST",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "CHIINV",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "CHITEST",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "CHOOSE",
        min_args: 2,
        max_args: None,
    },
    FunctionSpec {
        name: "CLEAR",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "CLOSE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "CLOSE.ALL",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "QUIT",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "CODE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "COMPLEX",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "CONFIDENCE",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "CONVERT",
        min_args: 3,
        // Public worksheet documentation describes three required arguments,
        // while the local BIFF FTAB metadata encodes the function with argc=8.
        max_args: Some(8),
    },
    FunctionSpec {
        name: "CUBEKPIMEMBER",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "CUBEMEMBER",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "CUBEMEMBERPROPERTY",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "CUBERANKEDMEMBER",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "CUBESET",
        min_args: 2,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "CUBESETCOUNT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "CUBEVALUE",
        min_args: 2,
        max_args: Some(255),
    },
    FunctionSpec {
        name: "CRITBINOM",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "CONCATENATE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "COUNT",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "COUNTIF",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "COUNTIFS",
        min_args: 2,
        max_args: Some(128),
    },
    FunctionSpec {
        name: "COUNTBLANK",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "CREATE.OBJECT",
        min_args: 1,
        max_args: Some(11),
    },
    FunctionSpec {
        name: "COPY",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "COUNTA",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "COLUMN",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "COLUMNS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "CORREL",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "COLUMN.WIDTH",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "CUSTOM.REPEAT",
        min_args: 0,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "CUMIPMT",
        min_args: 6,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "CUMPRINC",
        min_args: 6,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "COUPDAYBS",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "COUPDAYS",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "COUPDAYSNC",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "COUPNCD",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "COUPNUM",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "COUPPCD",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "COVAR",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "CUT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "DAYS360",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DAY",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DATEDIF",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DATEVALUE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DAVERAGE",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DEREF",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DCOUNT",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DCOUNTA",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DGET",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DMAX",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DMIN",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DPRODUCT",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DSTDEV",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DSTDEVP",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DSUM",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DVAR",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DVARP",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DURATION",
        min_args: 5,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "DB",
        min_args: 4,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "DBCS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DDB",
        min_args: 4,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "DISC",
        min_args: 4,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "VDB",
        min_args: 5,
        max_args: Some(7),
    },
    FunctionSpec {
        name: "DEC2HEX",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "DELETE.COMMAND",
        min_args: 0,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "DELETE.NAME",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "DELETE.MENU",
        min_args: 0,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DELETE.TOOLBAR",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DEFINE.NAME",
        min_args: 1,
        max_args: Some(7),
    },
    FunctionSpec {
        name: "DIALOG.BOX",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DIRECTORY",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DOLLARDE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "DOLLARFR",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "DOLLAR",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "DEGREES",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "DOCUMENTS",
        min_args: 0,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ECHO",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "EFFECT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ELSE",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "ELSE.IF",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "END.IF",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "ERF",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ERFC",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ERROR",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "EDIT.COLOR",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "EDIT.DELETE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "EDATE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "EVEN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "EXP",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "EXPONDIST",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "EVALUATE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "EXECUTE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "EXACT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FILL.DOWN",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "EXEC",
        min_args: 1,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "FILE.CLOSE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FACT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FACTDOUBLE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FILES",
        min_args: 0,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FILTER",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FILE.DELETE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FIND",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "FINDB",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "FDIST",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "FINV",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "FTEST",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FISHER",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FISHERINV",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FIXED",
        min_args: 1,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "FCLOSE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FONT.PROPERTIES",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FORMAT.NUMBER",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FOPEN",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FOR",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "FOR.CELL",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "FORECAST",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "FREQUENCY",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FV",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "FVSCHEDULE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FORMULA",
        min_args: 0,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FORMULA.ARRAY",
        min_args: 0,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FORMULA.FILL",
        min_args: 0,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FORMULA.GOTO",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FORMULA.FIND",
        min_args: 0,
        max_args: Some(12),
    },
    FunctionSpec {
        name: "FORMULA.REPLACE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FORMAT.FONT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FORMAT.TEXT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "FALSE",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "FPOS",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FREAD",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FREADLN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FSIZE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FWRITE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FWRITELN",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "FREEZE.PANES",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "GET.BAR",
        min_args: 0,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "GET.CELL",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GET.DEF",
        min_args: 1,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "GET.DOCUMENT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GET.FORMULA",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "GET.NAME",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GET.NOTE",
        min_args: 0,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "GET.OBJECT",
        min_args: 1,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "GETPIVOTDATA",
        min_args: 2,
        max_args: Some(128),
    },
    FunctionSpec {
        name: "GET.WINDOW",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GET.WORKBOOK",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GET.WORKSPACE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "GAMMALN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "GAMMADIST",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "GAMMAINV",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "GOTO",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "HALT",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "HIDE",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "HEX2DEC",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "HLOOKUP",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "HOUR",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "HYPERLINK",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "HYPGEOMDIST",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "IF",
        min_args: 1,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "IFERROR",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "INFO",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "INPUT",
        min_args: 1,
        max_args: Some(7),
    },
    FunctionSpec {
        name: "INSERT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "INDEX",
        min_args: 2,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "INTRATE",
        min_args: 4,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "INDIRECT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "INITIATE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "INTERCEPT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "IMABS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMAGINARY",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMARGUMENT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMCONJUGATE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMCOS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMDIV",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "IMEXP",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMLN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMLOG10",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMLOG2",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMPOWER",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "IMPRODUCT",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "IMREAL",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMSIN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMSQRT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IMSUB",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "IMSUM",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "ISBLANK",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "INT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "IPMT",
        min_args: 4,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "IRR",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ISERR",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISLOGICAL",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISNA",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISNONTEXT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISERROR",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISNUMBER",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISPMT",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "ISREF",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISTEXT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "OCT2DEC",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ODD",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ODDFPRICE",
        min_args: 8,
        max_args: Some(9),
    },
    FunctionSpec {
        name: "ODDFYIELD",
        min_args: 8,
        max_args: Some(9),
    },
    FunctionSpec {
        name: "ODDLPRICE",
        min_args: 7,
        max_args: Some(8),
    },
    FunctionSpec {
        name: "ODDLYIELD",
        min_args: 7,
        max_args: Some(8),
    },
    FunctionSpec {
        name: "KERNEL32.RTLCOPYMEMORY",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "KERNEL32.VIRTUALALLOC",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "KERNEL32.WRITEPROCESSMEMORY",
        min_args: 5,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "KURT",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "LAST.ERROR",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "LEFT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "LEFTB",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "LEN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "LENB",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "LN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "LOG",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "LOG10",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "LOGINV",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "LOGEST",
        min_args: 1,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "LOGNORMDIST",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "LOWER",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "LOOKUP",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "MATCH",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "MAX",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "MAXA",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "MESSAGE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "MDETERM",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "MID",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "MIDB",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "MIRR",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "MINUTE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "MINVERSE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "NA",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "N",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "MIN",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "MINA",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "MOD",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "MMULT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "MONTH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "NEW",
        min_args: 0,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "NEGBINOMDIST",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "NORMDIST",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "NORMINV",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "NORMSDIST",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "NORMSINV",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "NOTE",
        min_args: 0,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "NEXT",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "NOMINAL",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "NOT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "NOW",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "NPER",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "NETWORKDAYS",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "NPV",
        min_args: 2,
        max_args: None,
    },
    FunctionSpec {
        name: "OFFSET",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "ON.TIME",
        min_args: 2,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "PEARSON",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ON.ENTRY",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ON.KEY",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ON.SHEET",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "OPEN",
        min_args: 0,
        max_args: Some(17),
    },
    FunctionSpec {
        name: "OPEN.DIALOG",
        min_args: 0,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "PASTE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "PASTE.SPECIAL",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "OPTIONS.CALCULATION",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "OPTIONS.GENERAL",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "OPTIONS.VIEW",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "OR",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "OBJECT.PROTECTION",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "PATTERNS",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "PAUSE",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "PARSE.ERROR",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "PERCENTILE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "PERCENTRANK",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "POISSON",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "PMT",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "PPMT",
        min_args: 4,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "PRODUCT",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "PROB",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "PRINT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "PRESS.TOOL",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "PRECISION",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "PI",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "POKE",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "POWER",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "PROPER",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "PROTECT.DOCUMENT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "PV",
        min_args: 3,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "PRICE",
        min_args: 6,
        max_args: Some(7),
    },
    FunctionSpec {
        name: "PRICEDISC",
        min_args: 4,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "PRICEMAT",
        min_args: 5,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "QUARTILE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "QUOTIENT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "RADIANS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "RAND",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "RANDBETWEEN",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "RANK",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "RATE",
        min_args: 3,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "RECEIVED",
        min_args: 4,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "REGISTER",
        min_args: 3,
        max_args: None,
    },
    FunctionSpec {
        name: "REGISTER.ID",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "REFTEXT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "REPLACE",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "REPLACEB",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "RELREF",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "REMOVE.PAGE.BREAK",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "RETURN",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "RIGHT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "RIGHTB",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ROMAN",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "REPT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "REQUEST",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ROUND",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ROUNDUP",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "RTD",
        min_args: 3,
        max_args: Some(255),
    },
    FunctionSpec {
        name: "ROW",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ROW.HEIGHT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ROWS",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "RSQ",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "RUN",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "SAVE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SAVE.AS",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SAVE.DIALOG",
        min_args: 0,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "SEARCH",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "SEARCHB",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "SECOND",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "SEND.KEYS",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "SELECT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SELECT.LAST.CELL",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SELECTION",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "SHEET",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "SET.PAGE.BREAK",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SET.PRINT.TITLES",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SET.PRINT.AREA",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SET.NAME",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SET.VALUE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SHOW.DIALOG",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SIGN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "SIN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "SINH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "SERIESSUM",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "SKEW",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "SLN",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "SLOPE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SORT",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SQRT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "STANDARDIZE",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "STDEVA",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "STEP",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "STDEVPA",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "STEYX",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SYD",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "SUM",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "SUMIF",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "SUMIFS",
        min_args: 3,
        max_args: Some(129),
    },
    FunctionSpec {
        name: "SUMPRODUCT",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "SUBSTITUTE",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "SUBTOTAL",
        min_args: 2,
        max_args: None,
    },
    FunctionSpec {
        name: "SUMXMY2",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "T",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TBILLEQ",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "TBILLPRICE",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "TBILLYIELD",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "TAN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TANH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TDIST",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "TEXT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "TEXT.BOX",
        min_args: 1,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "TEXTREF",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "TERMINATE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TODAY",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "TRANSPOSE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TREND",
        min_args: 1,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "TRUNC",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "TRIM",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TRUE",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "VOLATILE",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "UPPER",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "UNREGISTER",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "UNHIDE",
        min_args: 0,
        max_args: Some(0),
    },
    FunctionSpec {
        name: "UNICODE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "USER",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "VALUE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "VLOOKUP",
        min_args: 3,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "WHILE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "WINDOWS",
        min_args: 0,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "WINDOW.MAXIMIZE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "WINDOW.RESTORE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "WINDOW.SIZE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "WINDOW.TITLE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "WORKBOOK.DELETE",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "WORKGROUP",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "YEAR",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "WORKDAY",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "WAIT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "WORKBOOK.ACTIVATE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "WORKBOOK.HIDE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "WORKBOOK.SELECT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "WORKBOOK.UNHIDE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "XIRR",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "XNPV",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "YEARFRAC",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "ZTEST",
        min_args: 2,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "ATAN2",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "BIN2DEC",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "BIN2HEX",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "BIN2OCT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "DATE",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "DEC2BIN",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "DEC2OCT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ERROR.TYPE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "FLOOR",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GESTEP",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "HEX2BIN",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "HEX2OCT",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ISEVEN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ISODD",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "MROUND",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "OCT2BIN",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "OCT2HEX",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SQRTPI",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TIME",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "TIMEVALUE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "TINV",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "TTEST",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "TRIMMEAN",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "TYPE",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "WEEKDAY",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "WEIBULL",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "COMBIN",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "DELTA",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GCD",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "GROWTH",
        min_args: 1,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "LCM",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "LINEST",
        min_args: 1,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "MULTINOMIAL",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "PERMUT",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "ROUNDDOWN",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SUMSQ",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "SUMX2MY2",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "SUMX2PY2",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "AVEDEV",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "DEVSQ",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "EOMONTH",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GEOMEAN",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "HARMEAN",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "LARGE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "MEDIAN",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "MDURATION",
        min_args: 5,
        max_args: Some(6),
    },
    FunctionSpec {
        name: "MODE",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "SMALL",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "STDEV",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "STDEVP",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "USDOLLAR",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "VAR",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "VARA",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "VARP",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "VARPA",
        min_args: 1,
        max_args: None,
    },
    FunctionSpec {
        name: "WEEKNUM",
        min_args: 1,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "YIELD",
        min_args: 6,
        max_args: Some(7),
    },
    FunctionSpec {
        name: "YIELDDISC",
        min_args: 4,
        max_args: Some(5),
    },
    FunctionSpec {
        name: "YIELDMAT",
        min_args: 5,
        max_args: Some(6),
    },
    // Legacy locale/host/runtime functions with lightweight handlers backed by
    // local Excel macro-sheet probes. Full locale or host-object behavior is
    // intentionally not modeled by these specs.
    FunctionSpec {
        name: "DATESTRING",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "GET.CHART.ITEM",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "GET.MOVIE",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "GET.PIVOT.TABLE",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "GET.PIVOT.FIELD",
        min_args: 3,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "GET.PIVOT.ITEM",
        min_args: 4,
        max_args: Some(4),
    },
    FunctionSpec {
        name: "ISTHAIDIGIT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "NAMES",
        min_args: 0,
        max_args: Some(3),
    },
    FunctionSpec {
        name: "NUMBERSTRING",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "PHONETIC",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "RESULT",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "RESUME",
        min_args: 0,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ROUNDBAHTDOWN",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "ROUNDBAHTUP",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "THAIDAYOFWEEK",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "THAIDIGIT",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "THAIMONTHOFYEAR",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "THAINUMSOUND",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "THAINUMSTRING",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "THAISTRINGLENGTH",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "THAIYEAR",
        min_args: 1,
        max_args: Some(1),
    },
    FunctionSpec {
        name: "SERIES",
        min_args: 2,
        max_args: Some(2),
    },
    FunctionSpec {
        name: "VBA.PROCEDURE.DEFINITION",
        min_args: 0,
        max_args: None,
    },
    FunctionSpec {
        name: "ZOOM",
        min_args: 0,
        max_args: None,
    },
];
