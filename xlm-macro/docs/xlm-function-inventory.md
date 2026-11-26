# XLM function inventory

This manually maintained inventory records support for the reviewed argument forms of BIFF FTAB/CETAB functions. The totals also include the worksheet and runtime handlers listed separately below. A handler or fixture alone does not establish full Excel compatibility.

## Support status

`supported` means the handler is intended to match documented deterministic Excel/XLM behavior for the implemented argument forms. `partial` means the function has an explicit handler, but it intentionally uses lightweight emulation, deterministic defaults, approximations, or no-backend behavior. `unsupported` means the function is known and inspected enough to explain why no handler exists yet. `unknown` means the function remains an inventory item for future research.

| status | count | meaning |
| --- | --- | --- |
|supported|390|Documented deterministic behavior or exact structural handler for implemented forms.|
|partial|488|Explicit handler exists, but behavior is intentionally approximate, deterministic, no-op, simulated, or backend-limited.|
|unsupported|0|Known function remains unimplemented for a documented reason.|
|unknown|0|Not inspected enough to classify beyond missing handler.|

## Partial support categories

| count | fixtures | category |
| --- | --- | --- |
|82|82|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|51|51|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|47|47|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|47|47|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|46|46|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|39|39|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|31|31|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|27|27|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|20|20|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|12|12|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|11|11|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|10|10|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|9|9|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|6|6|Clipboard/editing command is acknowledged with stable no-op success; selection contents and undo/edit state are not modeled.|
|6|6|Host introspection uses deterministic defaults observed in generated fixtures; no live UI/workbook backend is modeled.|
|5|5|DDE call shape is represented with deterministic placeholder results; no DDE server conversation is opened.|
|5|5|Dialog/user response is provided by deterministic environment emulation, not by interactive Excel UI.|
|4|4|Event-hook command is acknowledged with stable no-op success; live Excel event registration is not modeled.|
|4|4|External native call or registration is decoded and reported; arbitrary DLL/API execution is not performed.|
|4|4|Odd first/last coupon pricing and yield solving are fixture-checked against Excel examples and short/long odd-period probes; broader day-count edge parity needs more oracle coverage.|
|3|3|Macro-runtime helper uses the local Excel generic macro-sheet default value; full runtime stack introspection/control transfer is not modeled.|
|3|3|Pivot-table metadata lookup returns a deterministic no-backend Excel-style error; pivot cache/table state is not modeled.|
|3|3|Selected API behavior is simulated for common payload staging; this is not a general Windows API emulator.|
|3|3|Spelling/proofing command is acknowledged with stable no-op success; proofing UI and dictionaries are not modeled.|
|2|2|Host-object lookup uses the local Excel empty-workbook probe value; chart/movie object state is not modeled.|
|2|2|Legacy locale-specific helper returns the local Excel macro-sheet unavailable value in the lightweight evaluator; locale-specific rendering is not modeled.|
|2|2|Numeric approximation is fixture-checked against Excel for representative values, but not a complete high-precision special-function implementation.|
|1|1|Chart-series formula is acknowledged with a deterministic chart-backend-unavailable error; chart host state is not modeled.|
|1|1|East Asian phonetic extraction returns a deterministic locale-unavailable error; workbook phonetic metadata is not modeled.|
|1|1|Specialized depreciation logic is fixture-checked against Excel for coefficient and terminal-period behavior; broader edge-case parity needs more oracle coverage.|
|1|1|VBA project metadata lookup returns a deterministic no-backend error; VBA source/project inspection is not modeled here.|

## Native worksheet handlers outside encoded FTAB/CETAB tables

| function | table | spec | handler | fixtures | support | notes |
| --- | --- | --- | --- | --- | --- | --- |
|ARABIC||+|+||supported||
|UNICODE||+|+|+|supported||

## Runtime or pseudo handlers outside XLM function tables

These names are evaluator hooks, not encoded FTAB/CETAB XLM functions.

| function | table | spec | handler | fixtures | support | notes |
| --- | --- | --- | --- | --- | --- | --- |
|KERNEL32.RTLCOPYMEMORY||+|+|+|partial|Selected API behavior is simulated for common payload staging; this is not a general Windows API emulator.|
|KERNEL32.VIRTUALALLOC||+|+|+|partial|Selected API behavior is simulated for common payload staging; this is not a general Windows API emulator.|
|KERNEL32.WRITEPROCESSMEMORY||+|+|+|partial|Selected API behavior is simulated for common payload staging; this is not a general Windows API emulator.|

## Full inventory

| function | table | spec | handler | fixtures | support | notes |
| --- | --- | --- | --- | --- | --- | --- |
|A1.R1C1|CETAB[0x001E]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|ABS|FTAB[0x0018] argc=1|+|+||supported||
|ABSREF|FTAB[0x004F] argc=2|+|+|+|supported||
|ACCRINT|FTAB[0x01D5] argc=8|+|+|+|supported||
|ACCRINTM|FTAB[0x01D6] argc=5|+|+|+|supported||
|ACOS|FTAB[0x0063] argc=1|+|+|+|supported||
|ACOSH|FTAB[0x00E9] argc=1|+|+|+|supported||
|ACTIVATE|CETAB[0x0067]|+|+|+|supported||
|ACTIVATE.NEXT|CETAB[0x0068]|+|+|+|supported||
|ACTIVATE.NOTES|CETAB[0x0225]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|ACTIVATE.PREV|CETAB[0x0069]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|ACTIVE.CELL|FTAB[0x005E] argc=0|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|ACTIVE.CELL.FONT|CETAB[0x01DC]|+|+||supported||
|ADD.ARROW|CETAB[0x0051]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|ADD.BAR|FTAB[0x0097] argc=1|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|ADD.CHART.AUTOFORMAT|CETAB[0x0186]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|ADD.COMMAND|FTAB[0x0099] argc=5|+|+|+|supported||
|ADD.LIST.ITEM|CETAB[0x01C3]|+|+|+|supported||
|ADD.MENU|FTAB[0x0098] argc=4|+|+||supported||
|ADD.OVERLAY|CETAB[0x004B]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|ADD.PRINT.AREA|CETAB[0x020A]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|ADD.TOOL|CETAB[0x0115]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|ADD.TOOLBAR|FTAB[0x00FD] argc=2|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|ADDIN.MANAGER|CETAB[0x0141]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|ADDRESS|FTAB[0x00DB] argc=5|+|+|+|supported||
|ALERT|CETAB[0x0076]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|ALIGNMENT|CETAB[0x002B]|+|+||supported||
|AMORDEGRC|FTAB[0x01D2] argc=7|+|+|+|partial|Specialized depreciation logic is fixture-checked against Excel for coefficient and terminal-period behavior; broader edge-case parity needs more oracle coverage.|
|AMORLINC|FTAB[0x01D3] argc=7|+|+|+|supported||
|AND|FTAB[0x0024] argc=255|+|+|+|supported||
|APP.ACTIVATE|CETAB[0x007D]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|APP.ACTIVATE.MICROSOFT|CETAB[0x01D5]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|APP.MAXIMIZE|CETAB[0x00AD]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|APP.MINIMIZE|CETAB[0x00AC]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|APP.MOVE|CETAB[0x00AA]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|APP.RESTORE|CETAB[0x00A9]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|APP.SIZE|CETAB[0x00AB]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|APP.TITLE|FTAB[0x0106] argc=1|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|APPLY.NAMES|CETAB[0x0085]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|APPLY.STYLE|CETAB[0x00D4]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|ARABIC||+|+||supported||
|AREAS|FTAB[0x004B] argc=1|+|+|+|supported||
|ARGUMENT|FTAB[0x0051] argc=3|+|+|+|supported||
|ARRANGE.ALL|CETAB[0x000C]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|ASC|FTAB[0x00D6] argc=1|+|+|+|supported||
|ASIN|FTAB[0x0062] argc=1|+|+|+|supported||
|ASINH|FTAB[0x00E8] argc=1|+|+|+|supported||
|ASSIGN.TO.OBJECT|CETAB[0x00D5]|+|+|+|supported||
|ASSIGN.TO.TOOL|CETAB[0x0125]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|ATAN|FTAB[0x0012] argc=1|+|+|+|supported||
|ATAN2|FTAB[0x0061] argc=2|+|+|+|supported||
|ATANH|FTAB[0x00EA] argc=1|+|+|+|supported||
|ATTACH.TEXT|CETAB[0x0050]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|ATTACH.TOOLBARS|CETAB[0x0143]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|ATTRIBUTES|CETAB[0x00DB]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|AUTO.OUTLINE|CETAB[0x0189]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|AUTOCORRECT|CETAB[0x01E5]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|AVEDEV|FTAB[0x010D] argc=255|+|+|+|supported||
|AVERAGE|FTAB[0x0005] argc=255|+|+|+|supported||
|AVERAGEA|FTAB[0x0169] argc=255|+|+|+|supported||
|AVERAGEIF|FTAB[0x01E3] argc=3|+|+|+|supported||
|AVERAGEIFS|FTAB[0x01E4] argc=129|+|+|+|supported||
|AXES|CETAB[0x004E]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|BAHTTEXT|FTAB[0x0170] argc=1|+|+|+|supported||
|BEEP|CETAB[0x0000]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|BESSELI|FTAB[0x01AC] argc=2|+|+|+|supported||
|BESSELJ|FTAB[0x01A9] argc=2|+|+|+|supported||
|BESSELK|FTAB[0x01AA] argc=2|+|+|+|partial|Numeric approximation is fixture-checked against Excel for representative values, but not a complete high-precision special-function implementation.|
|BESSELY|FTAB[0x01AB] argc=2|+|+|+|partial|Numeric approximation is fixture-checked against Excel for representative values, but not a complete high-precision special-function implementation.|
|BETADIST|FTAB[0x010E] argc=5|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|BETAINV|FTAB[0x0110] argc=5|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|BIN2DEC|FTAB[0x0189] argc=1|+|+|+|supported||
|BIN2HEX|FTAB[0x018B] argc=2|+|+|+|supported||
|BIN2OCT|FTAB[0x018A] argc=2|+|+|+|supported||
|BINOMDIST|FTAB[0x0111] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|BORDER|CETAB[0x002D]|+|+||supported||
|BREAK|FTAB[0x00AD] argc=0|+|+|+|supported||
|BRING.TO.FRONT|CETAB[0x00AE]|+|+|+|supported||
|CALCULATE.DOCUMENT|CETAB[0x00A7]|+|+|+|supported||
|CALCULATE.NOW|CETAB[0x001F]|+|+|+|supported||
|CALCULATION|CETAB[0x0020]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|CALL|FTAB[0x0096] argc=255|+|+|+|partial|External native call or registration is decoded and reported; arbitrary DLL/API execution is not performed.|
|CALLER|FTAB[0x0059] argc=0|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|CANCEL.COPY|CETAB[0x0078]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|CANCEL.KEY|FTAB[0x00AA] argc=2|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|CEILING.PRECISE|FTAB[0x0120] argc=2|+|+|+|supported||
|CELL|FTAB[0x007D] argc=2|+|+|+|supported||
|CELL.PROTECTION|CETAB[0x002E]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|CHANGE.LINK|CETAB[0x00A6]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|CHAR|FTAB[0x006F] argc=1|+|+|+|supported||
|CHART.ADD.DATA|CETAB[0x0188]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|CHART.TREND|CETAB[0x015E]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|CHART.WIZARD|CETAB[0x0120]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|CHECK.COMMAND|FTAB[0x009B] argc=5|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|CHECKBOX.PROPERTIES|CETAB[0x01B3]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|CHIDIST|FTAB[0x0112] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|CHIINV|FTAB[0x0113] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|CHITEST|FTAB[0x0132] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|CHOOSE|FTAB[0x0064] argc=255|+|+|+|supported||
|CLEAN|FTAB[0x00A2] argc=1|+|+|+|supported||
|CLEAR|CETAB[0x0034]|+|+|+|supported||
|CLEAR.OUTLINE|CETAB[0x01C1]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|CLEAR.PRINT.AREA|CETAB[0x0209]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|CLEAR.ROUTING.SLIP|CETAB[0x01D4]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|CLOSE|CETAB[0x0010]|+|+||supported||
|CLOSE.ALL|CETAB[0x0003]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|CODE|FTAB[0x0079] argc=1|+|+|+|supported||
|COLOR.PALETTE|CETAB[0x00A1]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|COLUMN|FTAB[0x0009] argc=1|+|+|+|supported||
|COLUMN.WIDTH|CETAB[0x002F]|+|+||supported||
|COLUMNS|FTAB[0x004D] argc=1|+|+|+|supported||
|COMBIN|FTAB[0x0114] argc=2|+|+|+|supported||
|COMBINATION|CETAB[0x0049]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|COMPLEX|FTAB[0x019B] argc=3|+|+|+|supported||
|CONCATENATE|FTAB[0x0150] argc=255|+|+|+|supported||
|CONFIDENCE|FTAB[0x0115] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|CONSOLIDATE|CETAB[0x00BF]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|CONSTRAIN.NUMERIC|CETAB[0x0129]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|CONVERT|FTAB[0x01D4] argc=8|+|+|+|supported||
|COPY|CETAB[0x0032]|+|+|+|supported||
|COPY.CHART|CETAB[0x0093]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|COPY.PICTURE|CETAB[0x006C]|+|+|+|partial|Clipboard/editing command is acknowledged with stable no-op success; selection contents and undo/edit state are not modeled.|
|COPY.TOOL|CETAB[0x0127]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|CORREL|FTAB[0x0133] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|COS|FTAB[0x0010] argc=1|+|+|+|supported||
|COSH|FTAB[0x00E6] argc=1|+|+|+|supported||
|COUNT|FTAB[0x0000] argc=255|+|+|+|supported||
|COUNTA|FTAB[0x00A9] argc=255|+|+|+|supported||
|COUNTBLANK|FTAB[0x015B] argc=1|+|+|+|supported||
|COUNTIF|FTAB[0x015A] argc=2|+|+|+|supported||
|COUNTIFS|FTAB[0x01E1] argc=128|+|+|+|supported||
|COUPDAYBS|FTAB[0x01C4] argc=4|+|+|+|supported||
|COUPDAYS|FTAB[0x01C5] argc=4|+|+|+|supported||
|COUPDAYSNC|FTAB[0x01C6] argc=4|+|+|+|supported||
|COUPNCD|FTAB[0x01C7] argc=4|+|+|+|supported||
|COUPNUM|FTAB[0x01C8] argc=4|+|+|+|supported||
|COUPPCD|FTAB[0x01C9] argc=4|+|+|+|supported||
|COVAR|FTAB[0x0134] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|CREATE.NAMES|CETAB[0x003E]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|CREATE.OBJECT|FTAB[0x00EC] argc=11|+|+|+|supported||
|CREATE.PUBLISHER|CETAB[0x00D9]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|CRITBINOM|FTAB[0x0116] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|CUBEKPIMEMBER|FTAB[0x01DD] argc=4|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|CUBEMEMBER|FTAB[0x017D] argc=3|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|CUBEMEMBERPROPERTY|FTAB[0x017E] argc=3|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|CUBERANKEDMEMBER|FTAB[0x017F] argc=4|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|CUBESET|FTAB[0x01DE] argc=5|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|CUBESETCOUNT|FTAB[0x01DF] argc=1|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|CUBEVALUE|FTAB[0x017C] argc=255|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|CUMIPMT|FTAB[0x01C0] argc=6|+|+|+|supported||
|CUMPRINC|FTAB[0x01BF] argc=6|+|+|+|supported||
|CUSTOM.REPEAT|FTAB[0x00F0] argc=3|+|+||supported||
|CUSTOM.UNDO|FTAB[0x00EF] argc=2|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|CUSTOMIZE.TOOLBAR|CETAB[0x0114]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|CUT|CETAB[0x0031]|+|+|+|supported||
|DATA.DELETE|CETAB[0x0024]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|DATA.FIND|CETAB[0x0022]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|DATA.FIND.NEXT|CETAB[0x0063]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|DATA.FIND.PREV|CETAB[0x0064]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|DATA.FORM|CETAB[0x0092]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|DATA.LABEL|CETAB[0x017B]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|DATA.SERIES|CETAB[0x0028]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|DATE|FTAB[0x0041] argc=3|+|+|+|supported||
|DATEDIF|FTAB[0x015F] argc=3|+|+|+|supported||
|DATESTRING|FTAB[0x0160] argc=1|+|+|+|partial|Legacy locale-specific helper returns the local Excel macro-sheet unavailable value in the lightweight evaluator; locale-specific rendering is not modeled.|
|DATEVALUE|FTAB[0x008C] argc=1|+|+|+|supported||
|DAVERAGE|FTAB[0x002A] argc=3|+|+|+|supported||
|DAY|FTAB[0x0043] argc=1|+|+||supported||
|DAYS360|FTAB[0x00DC] argc=3|+|+|+|supported||
|DB|FTAB[0x00F7] argc=5|+|+|+|supported||
|DBCS|FTAB[0x00D7] argc=1|+|+|+|supported||
|DCOUNT|FTAB[0x0028] argc=3|+|+|+|supported||
|DCOUNTA|FTAB[0x00C7] argc=3|+|+|+|supported||
|DDB|FTAB[0x0090] argc=5|+|+|+|supported||
|DEC2BIN|FTAB[0x0183] argc=2|+|+|+|supported||
|DEC2HEX|FTAB[0x0184] argc=2|+|+|+|supported||
|DEC2OCT|FTAB[0x0185] argc=2|+|+|+|supported||
|DEFINE.NAME|CETAB[0x003D]|+|+|+|supported||
|DEFINE.STYLE|CETAB[0x00E5]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|DEGREES|FTAB[0x0157] argc=1|+|+|+|supported||
|DELETE.ARROW|CETAB[0x007E]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|DELETE.BAR|FTAB[0x00C8] argc=1|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|DELETE.CHART.AUTOFORMAT|CETAB[0x0187]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|DELETE.COMMAND|FTAB[0x009F] argc=4|+|+||supported||
|DELETE.FORMAT|CETAB[0x006F]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|DELETE.MENU|FTAB[0x009E] argc=3|+|+||supported||
|DELETE.NAME|CETAB[0x006E]|+|+|+|supported||
|DELETE.NOTE|CETAB[0x0223]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|DELETE.OVERLAY|CETAB[0x0099]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|DELETE.STYLE|CETAB[0x00A2]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|DELETE.TOOL|CETAB[0x0121]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|DELETE.TOOLBAR|FTAB[0x00FE] argc=1|+|+||supported||
|DELTA|FTAB[0x01A2] argc=2|+|+|+|supported||
|DEMOTE|CETAB[0x00CB]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|DEREF|FTAB[0x005A] argc=1|+|+|+|supported||
|DEVSQ|FTAB[0x013E] argc=255|+|+|+|supported||
|DGET|FTAB[0x00EB] argc=3|+|+|+|supported||
|DIALOG.BOX|FTAB[0x00A1] argc=1|+|+|+|partial|Dialog/user response is provided by deterministic environment emulation, not by interactive Excel UI.|
|DIRECTORY|FTAB[0x007B] argc=1|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|DISABLE.INPUT|CETAB[0x008C]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|DISC|FTAB[0x01B3] argc=5|+|+|+|supported||
|DISPLAY|CETAB[0x001B]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|DMAX|FTAB[0x002C] argc=3|+|+|+|supported||
|DMIN|FTAB[0x002B] argc=3|+|+|+|supported||
|DOCUMENTS|FTAB[0x005D] argc=2|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|DOLLAR|FTAB[0x000D] argc=2|+|+|+|supported||
|DOLLARDE|FTAB[0x01BB] argc=2|+|+|+|supported||
|DOLLARFR|FTAB[0x01BC] argc=2|+|+|+|supported||
|DPRODUCT|FTAB[0x00BD] argc=3|+|+|+|supported||
|DSTDEV|FTAB[0x002D] argc=3|+|+|+|supported||
|DSTDEVP|FTAB[0x00C3] argc=3|+|+|+|supported||
|DSUM|FTAB[0x0029] argc=3|+|+|+|supported||
|DUPLICATE|CETAB[0x00D3]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|DURATION|FTAB[0x01CA] argc=6|+|+|+|supported||
|DVAR|FTAB[0x002F] argc=3|+|+|+|supported||
|DVARP|FTAB[0x00C4] argc=3|+|+|+|supported||
|ECHO|FTAB[0x0057] argc=1|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|EDATE|FTAB[0x01C1] argc=2|+|+|+|supported||
|EDIT.COLOR|CETAB[0x00DF]|+|+|+|supported||
|EDIT.DELETE|CETAB[0x0036]|+|+|+|supported||
|EDIT.OBJECT|CETAB[0x0116]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|EDIT.REPEAT|CETAB[0x005A]|+|+|+|partial|Clipboard/editing command is acknowledged with stable no-op success; selection contents and undo/edit state are not modeled.|
|EDIT.SERIES|CETAB[0x00E4]|+|+|+|partial|Clipboard/editing command is acknowledged with stable no-op success; selection contents and undo/edit state are not modeled.|
|EDIT.TOOL|CETAB[0x0157]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|EDITBOX.PROPERTIES|CETAB[0x01B6]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|EDITION.OPTIONS|CETAB[0x00FB]|+|+|+|partial|Clipboard/editing command is acknowledged with stable no-op success; selection contents and undo/edit state are not modeled.|
|EFFECT|FTAB[0x01BE] argc=2|+|+|+|supported||
|ELSE|FTAB[0x00DF] argc=0|+|+|+|supported||
|ELSE.IF|FTAB[0x00E0] argc=1|+|+|+|supported||
|ENABLE.COMMAND|FTAB[0x009A] argc=5|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|ENABLE.OBJECT|CETAB[0x01BC]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|ENABLE.TIPWIZARD|CETAB[0x01DD]|+|+|+|partial|Spelling/proofing command is acknowledged with stable no-op success; proofing UI and dictionaries are not modeled.|
|ENABLE.TOOL|FTAB[0x0109] argc=3|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|END.IF|FTAB[0x00E1] argc=0|+|+|+|supported||
|ENTER.DATA|CETAB[0x00F3]|+|+|+|partial|Clipboard/editing command is acknowledged with stable no-op success; selection contents and undo/edit state are not modeled.|
|EOMONTH|FTAB[0x01C2] argc=2|+|+|+|supported||
|ERF|FTAB[0x01A7] argc=2|+|+|+|supported||
|ERFC|FTAB[0x01A8] argc=1|+|+|+|supported||
|ERROR|FTAB[0x0054] argc=2|+|+||supported||
|ERROR.TYPE|FTAB[0x0105] argc=1|+|+|+|supported||
|ERRORBAR.X|CETAB[0x01CF]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|ERRORBAR.Y|CETAB[0x01D0]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|EVALUATE|FTAB[0x0101] argc=1|+|+|+|supported||
|EVEN|FTAB[0x0117] argc=1|+|+|+|supported||
|EXACT|FTAB[0x0075] argc=2|+|+|+|supported||
|EXEC|FTAB[0x006E] argc=4|+|+|+|partial|External native call or registration is decoded and reported; arbitrary DLL/API execution is not performed.|
|EXECUTE|FTAB[0x00B2] argc=2|+|+|+|partial|DDE call shape is represented with deterministic placeholder results; no DDE server conversation is opened.|
|EXP|FTAB[0x0015] argc=1|+|+|+|supported||
|EXPONDIST|FTAB[0x0118] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|EXTEND.POLYGON|CETAB[0x010C]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|EXTRACT|CETAB[0x0023]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|FACT|FTAB[0x00B8] argc=1|+|+|+|supported||
|FACTDOUBLE|FTAB[0x019F] argc=1|+|+|+|supported||
|FALSE|FTAB[0x0023] argc=0|+|+|+|supported||
|FCLOSE|FTAB[0x0085] argc=1|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FDIST|FTAB[0x0119] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|FILE.CLOSE|CETAB[0x0090]|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FILE.DELETE|CETAB[0x0006]|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FILES|FTAB[0x00A6] argc=2|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FILL.AUTO|CETAB[0x0112]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FILL.DOWN|CETAB[0x0039]|+|+|+|supported||
|FILL.GROUP|CETAB[0x00C8]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FILL.LEFT|CETAB[0x0098]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FILL.RIGHT|CETAB[0x0038]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FILL.UP|CETAB[0x0097]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FILTER|CETAB[0x01BF]|+|+|+|supported||
|FILTER.ADVANCED|CETAB[0x0172]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|FILTER.SHOW.ALL|CETAB[0x01C0]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|FIND|FTAB[0x007C] argc=3|+|+|+|supported||
|FIND.FILE|CETAB[0x01DB]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|FINDB|FTAB[0x00CD] argc=3|+|+|+|supported||
|FINV|FTAB[0x011A] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|FISHER|FTAB[0x011B] argc=1|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|FISHERINV|FTAB[0x011C] argc=1|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|FIXED|FTAB[0x000E] argc=3|+|+|+|supported||
|FLOOR|FTAB[0x011D] argc=2|+|+|+|supported||
|FONT|CETAB[0x001A]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|FONT.PROPERTIES|CETAB[0x017D]|+|+||supported||
|FOPEN|FTAB[0x0084] argc=2|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FOR|FTAB[0x00AB] argc=4|+|+|+|supported||
|FOR.CELL|FTAB[0x00E2] argc=3|+|+||supported||
|FORECAST|FTAB[0x0135] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|FORMAT.AUTO|CETAB[0x010D]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|FORMAT.CHART|CETAB[0x01D1]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|FORMAT.CHARTTYPE|CETAB[0x01A7]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|FORMAT.FONT|CETAB[0x0096]|+|+||supported||
|FORMAT.LEGEND|CETAB[0x0058]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|FORMAT.MAIN|CETAB[0x00E1]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|FORMAT.MOVE|CETAB[0x0080]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|FORMAT.NUMBER|CETAB[0x002A]|+|+|+|supported||
|FORMAT.OVERLAY|CETAB[0x00E2]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|FORMAT.SHAPE|CETAB[0x010B]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|FORMAT.SIZE|CETAB[0x0081]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|FORMAT.TEXT|CETAB[0x0059]|+|+|+|supported||
|FORMULA|CETAB[0x0060]|+|+|+|supported||
|FORMULA.ARRAY|CETAB[0x0062]|+|+||supported||
|FORMULA.CONVERT|FTAB[0x00F1] argc=5|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FORMULA.FILL|CETAB[0x0061]|+|+|+|supported||
|FORMULA.FIND|CETAB[0x0040]|+|+|+|supported||
|FORMULA.FIND.NEXT|CETAB[0x0065]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FORMULA.FIND.PREV|CETAB[0x0066]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FORMULA.GOTO|CETAB[0x003F]|+|+|+|supported||
|FORMULA.REPLACE|CETAB[0x0082]|+|+|+|supported||
|FPOS|FTAB[0x008B] argc=2|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FREAD|FTAB[0x0088] argc=2|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FREADLN|FTAB[0x0087] argc=1|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FREEZE.PANES|CETAB[0x0087]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|FREQUENCY|FTAB[0x00FC] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|FSIZE|FTAB[0x0086] argc=1|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FTEST|FTAB[0x0136] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|FULL.SCREEN|CETAB[0x01A0]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|FUNCTION.WIZARD|CETAB[0x01C2]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|FV|FTAB[0x0039] argc=5|+|+|+|supported||
|FVSCHEDULE|FTAB[0x01DC] argc=2|+|+|+|supported||
|FWRITE|FTAB[0x008A] argc=2|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|FWRITELN|FTAB[0x0089] argc=2|+|+|+|partial|Uses an in-memory filesystem model for malware deobfuscation; it does not read, write, or enumerate the host filesystem.|
|GALLERY.3D.AREA|CETAB[0x00C1]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.3D.BAR|CETAB[0x0110]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.3D.COLUMN|CETAB[0x00C2]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.3D.LINE|CETAB[0x00C3]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.3D.PIE|CETAB[0x00C4]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.3D.SURFACE|CETAB[0x0111]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.AREA|CETAB[0x0043]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.BAR|CETAB[0x0044]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.COLUMN|CETAB[0x0045]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.CUSTOM|CETAB[0x0184]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.DOUGHNUT|CETAB[0x0158]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.LINE|CETAB[0x0046]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.PIE|CETAB[0x0047]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.RADAR|CETAB[0x00F9]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GALLERY.SCATTER|CETAB[0x0048]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|GAMMADIST|FTAB[0x011E] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|GAMMAINV|FTAB[0x011F] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|GAMMALN|FTAB[0x010F] argc=1|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|GCD|FTAB[0x01D9] argc=255|+|+|+|supported||
|GEOMEAN|FTAB[0x013F] argc=255|+|+|+|supported||
|GESTEP|FTAB[0x01A3] argc=2|+|+|+|supported||
|GET.BAR|FTAB[0x00B6] argc=4|+|+||supported||
|GET.CELL|FTAB[0x00B9] argc=2|+|+|+|supported||
|GET.CHART.ITEM|FTAB[0x00A0] argc=3|+|+|+|partial|Host-object lookup uses the local Excel empty-workbook probe value; chart/movie object state is not modeled.|
|GET.DEF|FTAB[0x0091] argc=3|+|+|+|supported||
|GET.DOCUMENT|FTAB[0x00BC] argc=2|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|GET.FORMULA|FTAB[0x006A] argc=1|+|+|+|supported||
|GET.LINK.INFO|FTAB[0x00F2] argc=4||+|+|partial|Host introspection uses deterministic defaults observed in generated fixtures; no live UI/workbook backend is modeled.|
|GET.MOVIE|FTAB[0x014F] argc=3|+|+|+|partial|Host-object lookup uses the local Excel empty-workbook probe value; chart/movie object state is not modeled.|
|GET.NAME|FTAB[0x006B] argc=2|+|+|+|supported||
|GET.NOTE|FTAB[0x00BF] argc=3|+|+|+|supported||
|GET.OBJECT|FTAB[0x00F6] argc=5|+|+|+|supported||
|GET.PIVOT.FIELD|FTAB[0x0154] argc=3|+|+|+|partial|Pivot-table metadata lookup returns a deterministic no-backend Excel-style error; pivot cache/table state is not modeled.|
|GET.PIVOT.ITEM|FTAB[0x0155] argc=4|+|+|+|partial|Pivot-table metadata lookup returns a deterministic no-backend Excel-style error; pivot cache/table state is not modeled.|
|GET.PIVOT.TABLE|FTAB[0x0153] argc=2|+|+|+|partial|Pivot-table metadata lookup returns a deterministic no-backend Excel-style error; pivot cache/table state is not modeled.|
|GET.TOOL|FTAB[0x0103] argc=3||+|+|partial|Host introspection uses deterministic defaults observed in generated fixtures; no live UI/workbook backend is modeled.|
|GET.TOOLBAR|FTAB[0x0102] argc=2||+|+|partial|Host introspection uses deterministic defaults observed in generated fixtures; no live UI/workbook backend is modeled.|
|GET.WINDOW|FTAB[0x00BB] argc=2|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|GET.WORKBOOK|FTAB[0x010C] argc=2|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|GET.WORKSPACE|FTAB[0x00BA] argc=1|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|GETPIVOTDATA|FTAB[0x0166] argc=128|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|GOAL.SEEK|CETAB[0x00C6]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|GOTO|FTAB[0x0035] argc=1|+|+|+|supported||
|GRIDLINES|CETAB[0x004C]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|GROUP|FTAB[0x00F5] argc=0|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|GROWTH|FTAB[0x0034] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|HALT|FTAB[0x0036] argc=1|+|+|+|supported||
|HARMEAN|FTAB[0x0140] argc=255|+|+|+|supported||
|HELP|FTAB[0x00B5] argc=1|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|HEX2BIN|FTAB[0x0180] argc=2|+|+|+|supported||
|HEX2DEC|FTAB[0x0181] argc=1|+|+|+|supported||
|HEX2OCT|FTAB[0x0182] argc=2|+|+|+|supported||
|HIDE|CETAB[0x005D]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|HIDE.DIALOG|CETAB[0x01BA]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|HIDE.OBJECT|CETAB[0x00D7]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|HIDEALL.INKANNOTS|CETAB[0x0328]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|HIDEALL.NOTES|CETAB[0x0222]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|HIDECURR.NOTE|CETAB[0x0221]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|HLINE|CETAB[0x0071]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|HLOOKUP|FTAB[0x0065] argc=4|+|+|+|supported||
|HOUR|FTAB[0x0047] argc=1|+|+|+|supported||
|HPAGE|CETAB[0x0073]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|HSCROLL|CETAB[0x0075]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|HYPERLINK|FTAB[0x0167] argc=2|+|+|+|supported||
|HYPGEOMDIST|FTAB[0x0121] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|IF|FTAB[0x0001] argc=3|+|+|+|supported||
|IFERROR|FTAB[0x01E0] argc=2|+|+|+|supported||
|IMABS|FTAB[0x018F] argc=1|+|+|+|supported||
|IMAGINARY|FTAB[0x0199] argc=1|+|+|+|supported||
|IMARGUMENT|FTAB[0x0197] argc=1|+|+|+|supported||
|IMCONJUGATE|FTAB[0x0198] argc=1|+|+|+|supported||
|IMCOS|FTAB[0x0195] argc=1|+|+|+|supported||
|IMDIV|FTAB[0x018D] argc=2|+|+|+|supported||
|IMEXP|FTAB[0x0196] argc=1|+|+|+|supported||
|IMLN|FTAB[0x0191] argc=1|+|+|+|supported||
|IMLOG10|FTAB[0x0193] argc=1|+|+|+|supported||
|IMLOG2|FTAB[0x0192] argc=1|+|+|+|supported||
|IMPOWER|FTAB[0x018E] argc=2|+|+|+|supported||
|IMPRODUCT|FTAB[0x019D] argc=255|+|+|+|supported||
|IMREAL|FTAB[0x019A] argc=1|+|+|+|supported||
|IMSIN|FTAB[0x0194] argc=1|+|+|+|supported||
|IMSQRT|FTAB[0x0190] argc=1|+|+|+|supported||
|IMSUB|FTAB[0x018C] argc=2|+|+|+|supported||
|IMSUM|FTAB[0x019C] argc=255|+|+|+|supported||
|INDEX|FTAB[0x001D] argc=4|+|+|+|supported||
|INDIRECT|FTAB[0x0094] argc=2|+|+|+|supported||
|INFO|FTAB[0x00F4] argc=1|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|INITIATE|FTAB[0x00AF] argc=2|+|+|+|partial|DDE call shape is represented with deterministic placeholder results; no DDE server conversation is opened.|
|INPUT|FTAB[0x0068] argc=7|+|+|+|partial|Dialog/user response is provided by deterministic environment emulation, not by interactive Excel UI.|
|INSERT|CETAB[0x0037]|+|+|+|supported||
|INSERT.MAP.OBJECT|CETAB[0x01FE]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|INSERT.OBJECT|CETAB[0x0103]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|INSERT.PICTURE|CETAB[0x0156]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|INSERT.TITLE|CETAB[0x017C]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|INSERTDATATABLE|CETAB[0x01E0]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|INT|FTAB[0x0019] argc=1|+|+||supported||
|INTERCEPT|FTAB[0x0137] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|INTRATE|FTAB[0x01B1] argc=5|+|+|+|supported||
|IPMT|FTAB[0x00A7] argc=6|+|+|+|supported||
|IRR|FTAB[0x003E] argc=2|+|+|+|supported||
|ISBLANK|FTAB[0x0081] argc=1|+|+|+|supported||
|ISERR|FTAB[0x007E] argc=1|+|+|+|supported||
|ISERROR|FTAB[0x0003] argc=1|+|+|+|supported||
|ISEVEN|FTAB[0x01A4] argc=1|+|+|+|supported||
|ISLOGICAL|FTAB[0x00C6] argc=1|+|+|+|supported||
|ISNA|FTAB[0x0002] argc=1|+|+|+|supported||
|ISNONTEXT|FTAB[0x00BE] argc=1|+|+|+|supported||
|ISNUMBER|FTAB[0x0080] argc=1|+|+|+|supported||
|ISODD|FTAB[0x01A5] argc=1|+|+|+|supported||
|ISPMT|FTAB[0x015E] argc=4|+|+|+|supported||
|ISREF|FTAB[0x0069] argc=1|+|+|+|supported||
|ISTEXT|FTAB[0x007F] argc=1|+|+|+|supported||
|ISTHAIDIGIT|FTAB[0x0177] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|JUSTIFY|CETAB[0x005C]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|KERNEL32.RTLCOPYMEMORY||+|+|+|partial|Selected API behavior is simulated for common payload staging; this is not a general Windows API emulator.|
|KERNEL32.VIRTUALALLOC||+|+|+|partial|Selected API behavior is simulated for common payload staging; this is not a general Windows API emulator.|
|KERNEL32.WRITEPROCESSMEMORY||+|+|+|partial|Selected API behavior is simulated for common payload staging; this is not a general Windows API emulator.|
|KURT|FTAB[0x0142] argc=255|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|LABEL.PROPERTIES|CETAB[0x01B4]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|LARGE|FTAB[0x0145] argc=2|+|+|+|supported||
|LAST.ERROR|FTAB[0x00EE] argc=0|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|LAYOUT|CETAB[0x0207]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|LCM|FTAB[0x01DB] argc=255|+|+|+|supported||
|LEFT|FTAB[0x0067] argc=2<br>FTAB[0x0073] argc=2|+|+|+|supported||
|LEFTB|FTAB[0x00D0] argc=2|+|+|+|supported||
|LEGEND|CETAB[0x004F]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|LEN|FTAB[0x0020] argc=1|+|+|+|supported||
|LENB|FTAB[0x00D3] argc=1|+|+|+|supported||
|LINE.PRINT|CETAB[0x00F0]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|LINEST|FTAB[0x0031] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|LINK.COMBO|CETAB[0x01B8]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|LINK.FORMAT|CETAB[0x01A8]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|LIST.NAMES|CETAB[0x008F]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|LISTBOX.PROPERTIES|CETAB[0x01B5]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|LN|FTAB[0x0016] argc=1|+|+|+|supported||
|LOG|FTAB[0x006D] argc=2|+|+|+|supported||
|LOG10|FTAB[0x0017] argc=1|+|+|+|supported||
|LOGEST|FTAB[0x0033] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|LOGINV|FTAB[0x0123] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|LOGNORMDIST|FTAB[0x0122] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|LOOKUP|FTAB[0x001C] argc=3|+|+|+|supported||
|LOWER|FTAB[0x0070] argc=1|+|+|+|supported||
|MACRO.OPTIONS|CETAB[0x017E]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|MAIL.ADD.MAILER|CETAB[0x0175]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.DELETE.MAILER|CETAB[0x0176]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.EDIT.MAILER|CETAB[0x01D6]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.FORWARD|CETAB[0x0179]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.LOGOFF|CETAB[0x01D3]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.LOGON|CETAB[0x0153]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.NEXT.LETTER|CETAB[0x017A]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.REPLY|CETAB[0x0177]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.REPLY.ALL|CETAB[0x0178]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIL.SEND.MAILER|CETAB[0x01E2]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|MAIN.CHART|CETAB[0x0055]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|MAIN.CHART.TYPE|CETAB[0x00B9]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|MATCH|FTAB[0x0040] argc=3|+|+|+|supported||
|MAX|FTAB[0x0007] argc=255|+|+|+|supported||
|MAXA|FTAB[0x016A] argc=255|+|+|+|supported||
|MDETERM|FTAB[0x00A3] argc=1|+|+|+|supported||
|MDURATION|FTAB[0x01CB] argc=6|+|+|+|supported||
|MEDIAN|FTAB[0x00E3] argc=255|+|+|+|supported||
|MENU.EDITOR|CETAB[0x0142]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|MERGE.STYLES|CETAB[0x00FA]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|MESSAGE|CETAB[0x007A]|+|+||supported||
|MID|FTAB[0x001F] argc=3|+|+|+|supported||
|MIDB|FTAB[0x00D2] argc=3|+|+|+|supported||
|MIN|FTAB[0x0006] argc=255|+|+|+|supported||
|MINA|FTAB[0x016B] argc=255|+|+|+|supported||
|MINUTE|FTAB[0x0048] argc=1|+|+|+|supported||
|MINVERSE|FTAB[0x00A4] argc=1|+|+|+|supported||
|MIRR|FTAB[0x003D] argc=3|+|+|+|supported||
|MMULT|FTAB[0x00A5] argc=2|+|+|+|supported||
|MOD|FTAB[0x0027] argc=2|+|+|+|supported||
|MODE|FTAB[0x014A] argc=255|+|+|+|supported||
|MONTH|FTAB[0x0044] argc=1|+|+|+|supported||
|MOVE.BRK|CETAB[0x020B]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|MOVE.TOOL|CETAB[0x0122]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|MOVIE.COMMAND|FTAB[0x014E] argc=4|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|MROUND|FTAB[0x01A6] argc=2|+|+|+|supported||
|MSOCHECKS|CETAB[0x0205]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|MULTINOMIAL|FTAB[0x01DA] argc=255|+|+|+|supported||
|N|FTAB[0x0083] argc=1|+|+|+|supported||
|NA|FTAB[0x000A] argc=0|+|+|+|supported||
|NAMES|FTAB[0x007A] argc=3|+|+|+|partial|Macro-runtime helper uses the local Excel generic macro-sheet default value; full runtime stack introspection/control transfer is not modeled.|
|NEGBINOMDIST|FTAB[0x0124] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|NETWORKDAYS|FTAB[0x01D8] argc=3|+|+|+|supported||
|NEW|CETAB[0x0077]|+|+||supported||
|NEW.WINDOW|CETAB[0x000B]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|NEWWEBQUERY|CETAB[0x029B]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|NEXT|FTAB[0x00AE] argc=0|+|+|+|supported||
|NOMINAL|FTAB[0x01BD] argc=2|+|+|+|supported||
|NORMAL|CETAB[0x0206]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|NORMDIST|FTAB[0x0125] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|NORMINV|FTAB[0x0127] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|NORMSDIST|FTAB[0x0126] argc=1|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|NORMSINV|FTAB[0x0128] argc=1|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|NOT|FTAB[0x0026] argc=1|+|+|+|supported||
|NOTE|FTAB[0x00C0] argc=4|+|+|+|supported||
|NOW|FTAB[0x004A] argc=0|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|NPER|FTAB[0x003A] argc=5|+|+|+|supported||
|NPV|FTAB[0x000B] argc=254|+|+|+|supported||
|NUMBERSTRING|FTAB[0x0161] argc=2|+|+|+|partial|Legacy locale-specific helper returns the local Excel macro-sheet unavailable value in the lightweight evaluator; locale-specific rendering is not modeled.|
|OBJECT.PROPERTIES|CETAB[0x00CF]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|OBJECT.PROTECTION|CETAB[0x00D6]|+|+|+|supported||
|OCT2BIN|FTAB[0x0186] argc=2|+|+|+|supported||
|OCT2DEC|FTAB[0x0188] argc=1|+|+|+|supported||
|OCT2HEX|FTAB[0x0187] argc=2|+|+|+|supported||
|ODD|FTAB[0x012A] argc=1|+|+|+|supported||
|ODDFPRICE|FTAB[0x01CE] argc=255|+|+|+|partial|Odd first/last coupon pricing and yield solving are fixture-checked against Excel examples and short/long odd-period probes; broader day-count edge parity needs more oracle coverage.|
|ODDFYIELD|FTAB[0x01CF] argc=255|+|+|+|partial|Odd first/last coupon pricing and yield solving are fixture-checked against Excel examples and short/long odd-period probes; broader day-count edge parity needs more oracle coverage.|
|ODDLPRICE|FTAB[0x01CC] argc=255|+|+|+|partial|Odd first/last coupon pricing and yield solving are fixture-checked against Excel examples and short/long odd-period probes; broader day-count edge parity needs more oracle coverage.|
|ODDLYIELD|FTAB[0x01CD] argc=255|+|+|+|partial|Odd first/last coupon pricing and yield solving are fixture-checked against Excel examples and short/long odd-period probes; broader day-count edge parity needs more oracle coverage.|
|OFFSET|FTAB[0x004E] argc=5|+|+|+|supported||
|ON.DATA|CETAB[0x008B]|+|+|+|partial|Event-hook command is acknowledged with stable no-op success; live Excel event registration is not modeled.|
|ON.DOUBLECLICK|CETAB[0x0117]|+|+|+|partial|Event-hook command is acknowledged with stable no-op success; live Excel event registration is not modeled.|
|ON.ENTRY|CETAB[0x0118]|+|+||supported||
|ON.KEY|CETAB[0x00A8]|+|+||supported||
|ON.RECALC|CETAB[0x00E3]|+|+|+|partial|Event-hook command is acknowledged with stable no-op success; live Excel event registration is not modeled.|
|ON.SHEET|CETAB[0x01D7]|+|+|+|supported||
|ON.TIME|CETAB[0x0094]|+|+|+|supported||
|ON.WINDOW|CETAB[0x008A]|+|+|+|partial|Event-hook command is acknowledged with stable no-op success; live Excel event registration is not modeled.|
|OPEN|CETAB[0x0001]|+|+|+|supported||
|OPEN.DIALOG|FTAB[0x0163] argc=4|+|+|+|partial|Dialog/user response is provided by deterministic environment emulation, not by interactive Excel UI.|
|OPEN.LINKS|CETAB[0x0002]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|OPEN.MAIL|CETAB[0x00BC]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|OPEN.TEXT|CETAB[0x01B9]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|OPTIONS.CALCULATION|CETAB[0x013E]|+|+||supported||
|OPTIONS.CHART|CETAB[0x0145]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OPTIONS.EDIT|CETAB[0x013F]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OPTIONS.GENERAL|CETAB[0x0164]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|OPTIONS.LISTS.ADD|CETAB[0x01CA]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|OPTIONS.LISTS.DELETE|CETAB[0x01CB]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|OPTIONS.LISTS.GET|FTAB[0x015D] argc=1||+|+|partial|Host introspection uses deterministic defaults observed in generated fixtures; no live UI/workbook backend is modeled.|
|OPTIONS.ME|CETAB[0x0287]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OPTIONS.MENONO|CETAB[0x01FF]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OPTIONS.SAVE|CETAB[0x02F1]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OPTIONS.SPELL|CETAB[0x02F3]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OPTIONS.TRANSITION|CETAB[0x0163]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OPTIONS.VIEW|CETAB[0x0140]|+|+||supported||
|OR|FTAB[0x0025] argc=255|+|+|+|supported||
|OUTLINE|CETAB[0x008E]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|OVERLAY|CETAB[0x0056]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|OVERLAY.CHART.TYPE|CETAB[0x00BA]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|PAGE.SETUP|CETAB[0x0007]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|PARSE|CETAB[0x005B]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PASTE|CETAB[0x0033]|+|+|+|supported||
|PASTE.LINK|CETAB[0x007C]|+|+|+|partial|Clipboard/editing command is acknowledged with stable no-op success; selection contents and undo/edit state are not modeled.|
|PASTE.PICTURE|CETAB[0x00FC]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|PASTE.PICTURE.LINK|CETAB[0x00FD]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|PASTE.SPECIAL|CETAB[0x0035]|+|+|+|supported||
|PASTE.TOOL|CETAB[0x012A]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|PATTERNS|CETAB[0x0054]|+|+||supported||
|PAUSE|FTAB[0x00F8] argc=1|+|+|+|supported||
|PEARSON|FTAB[0x0138] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|PERCENTILE|FTAB[0x0148] argc=2|+|+|+|supported||
|PERCENTRANK|FTAB[0x0149] argc=3|+|+|+|supported||
|PERMUT|FTAB[0x012B] argc=2|+|+|+|supported||
|PHONETIC|FTAB[0x0168] argc=1|+|+|+|partial|East Asian phonetic extraction returns a deterministic locale-unavailable error; workbook phonetic metadata is not modeled.|
|PI|FTAB[0x0013] argc=0|+|+|+|supported||
|PICKLIST|CETAB[0x01EB]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|PIVOT.ADD.DATA|FTAB[0x0152] argc=9|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.ADD.FIELDS|CETAB[0x013C]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.FIELD|CETAB[0x013A]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.FIELD.GROUP|CETAB[0x01B1]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.FIELD.PROPERTIES|CETAB[0x0139]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|PIVOT.FIELD.UNGROUP|CETAB[0x01B2]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.ITEM|CETAB[0x013B]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.ITEM.PROPERTIES|CETAB[0x0160]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|PIVOT.REFRESH|CETAB[0x01B7]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.SHOW.PAGES|CETAB[0x01A5]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PIVOT.TABLE.CHART|CETAB[0x02A1]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|PIVOT.TABLE.WIZARD|CETAB[0x0138]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|PMT|FTAB[0x003B] argc=5|+|+|+|supported||
|POISSON|FTAB[0x012C] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|POKE|FTAB[0x00B1] argc=3|+|+|+|partial|DDE call shape is represented with deterministic placeholder results; no DDE server conversation is opened.|
|POST.DOCUMENT|CETAB[0x01E9]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|POWER|FTAB[0x0151] argc=2|+|+|+|supported||
|PPMT|FTAB[0x00A8] argc=6|+|+|+|supported||
|PRECISION|CETAB[0x001D]|+|+|+|supported||
|PREFERRED|CETAB[0x004A]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|PRESS.TOOL|FTAB[0x010A] argc=3|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|PRICE|FTAB[0x01B9] argc=7|+|+|+|supported||
|PRICEDISC|FTAB[0x01B4] argc=5|+|+|+|supported||
|PRICEMAT|FTAB[0x01AF] argc=6|+|+|+|supported||
|PRINT|CETAB[0x0008]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|PRINT.PREVIEW|CETAB[0x00DE]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|PRINTER.SETUP|CETAB[0x0009]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|PROB|FTAB[0x013D] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|PRODUCT|FTAB[0x00B7] argc=255|+|+|+|supported||
|PROMOTE|CETAB[0x00CA]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|PROPER|FTAB[0x0072] argc=1|+|+|+|supported||
|PROTECT.DOCUMENT|CETAB[0x001C]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|PROTECT.REVISIONS|CETAB[0x026C]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|PUSHBUTTON.PROPERTIES|CETAB[0x01BD]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|PV|FTAB[0x0038] argc=5|+|+|+|supported||
|QUARTILE|FTAB[0x0147] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|QUIT|CETAB[0x000A]|+|+||supported||
|QUOTIENT|FTAB[0x01A1] argc=2|+|+||supported||
|RADIANS|FTAB[0x0156] argc=1|+|+|+|supported||
|RAND|FTAB[0x003F] argc=0|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|RANDBETWEEN|FTAB[0x01D0] argc=2|+|+||supported||
|RANK|FTAB[0x00D8] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|RATE|FTAB[0x003C] argc=6|+|+|+|supported||
|RECEIVED|FTAB[0x01B2] argc=5|+|+|+|supported||
|REFTEXT|FTAB[0x0092] argc=2|+|+|+|supported||
|REGISTER|FTAB[0x0095] argc=255|+|+|+|partial|External native call or registration is decoded and reported; arbitrary DLL/API execution is not performed.|
|REGISTER.ID|FTAB[0x010B] argc=3|+|+|+|partial|External native call or registration is decoded and reported; arbitrary DLL/API execution is not performed.|
|RELREF|FTAB[0x0050] argc=2|+|+|+|supported||
|REMOVE.LIST.ITEM|CETAB[0x01C5]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|REMOVE.PAGE.BREAK|CETAB[0x0019]|+|+|+|supported||
|RENAME.COMMAND|FTAB[0x009C] argc=5|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|RENAME.OBJECT|CETAB[0x0190]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|REPLACE|FTAB[0x0077] argc=4|+|+|+|supported||
|REPLACE.FONT|CETAB[0x0086]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|REPLACEB|FTAB[0x00CF] argc=4|+|+|+|supported||
|REPT|FTAB[0x001E] argc=2|+|+|+|supported||
|REQUEST|FTAB[0x00B0] argc=2|+|+|+|partial|DDE call shape is represented with deterministic placeholder results; no DDE server conversation is opened.|
|RESET.TOOL|CETAB[0x0128]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|RESET.TOOLBAR|FTAB[0x0100] argc=1|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|RESTART|FTAB[0x00B4] argc=1|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|RESULT|FTAB[0x0060] argc=1|+|+|+|partial|Macro-runtime helper uses the local Excel generic macro-sheet default value; full runtime stack introspection/control transfer is not modeled.|
|RESUME|FTAB[0x00FB] argc=1|+|+|+|partial|Macro-runtime helper uses the local Excel generic macro-sheet default value; full runtime stack introspection/control transfer is not modeled.|
|RETURN|FTAB[0x0037] argc=1|+|+|+|supported||
|RIGHT|FTAB[0x0074] argc=2|+|+|+|supported||
|RIGHTB|FTAB[0x00D1] argc=2|+|+|+|supported||
|RM.PRINT.AREA|CETAB[0x0208]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|ROMAN|FTAB[0x0162] argc=2|+|+|+|supported||
|ROUND|FTAB[0x001B] argc=2|+|+|+|supported||
|ROUNDBAHTDOWN|FTAB[0x0178] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|ROUNDBAHTUP|FTAB[0x0179] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|ROUNDDOWN|FTAB[0x00D5] argc=2|+|+|+|supported||
|ROUNDUP|FTAB[0x00D4] argc=2|+|+||supported||
|ROUTE.DOCUMENT|CETAB[0x0152]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|ROUTING.SLIP|CETAB[0x0150]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|ROW|FTAB[0x0008] argc=1|+|+|+|supported||
|ROW.HEIGHT|CETAB[0x007F]|+|+|+|supported||
|ROWS|FTAB[0x004C] argc=1|+|+|+|supported||
|RSQ|FTAB[0x0139] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|RTD|FTAB[0x017B] argc=255|+|+|+|partial|External data backend is not implemented; handler returns deterministic no-backend Excel-style errors.|
|RUN|CETAB[0x0011]|+|+|+|supported||
|SAVE|CETAB[0x0004]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|SAVE.AS|CETAB[0x0005]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|SAVE.COPY.AS|CETAB[0x01C8]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|SAVE.DIALOG|FTAB[0x0164] argc=5|+|+|+|partial|Dialog/user response is provided by deterministic environment emulation, not by interactive Excel UI.|
|SAVE.NEW.OBJECT|CETAB[0x00D0]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SAVE.TOOLBAR|FTAB[0x0108] argc=2|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|SAVE.WORKBOOK|CETAB[0x0091]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|SAVE.WORKSPACE|CETAB[0x011D]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|SCALE|CETAB[0x0057]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|SCENARIO.ADD|CETAB[0x0133]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCENARIO.CELLS|CETAB[0x0131]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCENARIO.DELETE|CETAB[0x0132]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCENARIO.EDIT|CETAB[0x0134]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCENARIO.GET|FTAB[0x015C] argc=2||+|+|partial|Host introspection uses deterministic defaults observed in generated fixtures; no live UI/workbook backend is modeled.|
|SCENARIO.MERGE|CETAB[0x01D9]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCENARIO.SHOW|CETAB[0x0135]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCENARIO.SHOW.NEXT|CETAB[0x0136]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCENARIO.SUMMARY|CETAB[0x0137]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SCROLLBAR.PROPERTIES|CETAB[0x01A4]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SEARCH|FTAB[0x0052] argc=3|+|+|+|supported||
|SEARCHB|FTAB[0x00CE] argc=3|+|+|+|supported||
|SECOND|FTAB[0x0049] argc=1|+|+|+|supported||
|SELECT|CETAB[0x006D]|+|+|+|supported||
|SELECT.ALL|CETAB[0x018C]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SELECT.CHART|CETAB[0x0052]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|SELECT.END|CETAB[0x00BB]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SELECT.LAST.CELL|CETAB[0x0041]|+|+|+|supported||
|SELECT.LIST.ITEM|CETAB[0x01C6]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SELECT.PLOT.AREA|CETAB[0x0053]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|SELECT.SPECIAL|CETAB[0x0084]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SELECTION|FTAB[0x005F] argc=0|+|+|+|supported||
|SEND.KEYS|CETAB[0x0083]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|SEND.MAIL|CETAB[0x00BD]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|SEND.TO.BACK|CETAB[0x00AF]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|SERIES|FTAB[0x005C] argc=2|+|+|+|partial|Chart-series formula is acknowledged with a deterministic chart-backend-unavailable error; chart host state is not modeled.|
|SERIES.AXES|CETAB[0x01CC]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|SERIES.ORDER|CETAB[0x01D2]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|SERIES.X|CETAB[0x01CD]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|SERIES.Y|CETAB[0x01CE]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|SERIESSUM|FTAB[0x019E] argc=4|+|+|+|supported||
|SET.CONTROL.VALUE|CETAB[0x01C7]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SET.CRITERIA|CETAB[0x0026]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SET.DATABASE|CETAB[0x0025]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SET.DIALOG.DEFAULT|CETAB[0x01BE]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SET.DIALOG.FOCUS|CETAB[0x01BB]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SET.EXTRACT|CETAB[0x00D8]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SET.LIST.ITEM|CETAB[0x01C4]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SET.NAME|FTAB[0x0058] argc=2|+|+|+|supported||
|SET.PAGE.BREAK|CETAB[0x0018]|+|+|+|supported||
|SET.PREFERRED|CETAB[0x004D]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SET.PRINT.AREA|CETAB[0x0016]|+|+|+|supported||
|SET.PRINT.TITLES|CETAB[0x0017]|+|+||supported||
|SET.UPDATE.STATUS|CETAB[0x009F]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SET.VALUE|FTAB[0x006C] argc=2|+|+|+|supported||
|SHARE|CETAB[0x00D1]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SHARE.NAME|CETAB[0x00D2]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SHEET|CETAB[0x000F]|+|+|+|supported||
|SHEET.BACKGROUND|CETAB[0x01FD]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SHORT.MENUS|CETAB[0x009B]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|SHOW.ACTIVE.CELL|CETAB[0x0042]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SHOW.BAR|FTAB[0x009D] argc=1|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|SHOW.CLIPBOARD|CETAB[0x0079]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|SHOW.DETAIL|CETAB[0x00CC]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SHOW.DIALOG|CETAB[0x018B]|+|+|+|partial|Dialog/user response is provided by deterministic environment emulation, not by interactive Excel UI.|
|SHOW.INFO|CETAB[0x0088]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|SHOW.LEVELS|CETAB[0x00E0]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SHOW.TOOLBAR|CETAB[0x00DC]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|SIGN|FTAB[0x001A] argc=1|+|+|+|supported||
|SIN|FTAB[0x000F] argc=1|+|+|+|supported||
|SINH|FTAB[0x00E5] argc=1|+|+|+|supported||
|SKEW|FTAB[0x0143] argc=255|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|SLN|FTAB[0x008E] argc=3|+|+|+|supported||
|SLOPE|FTAB[0x013B] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|SMALL|FTAB[0x0146] argc=2|+|+|+|supported||
|SORT|CETAB[0x0027]|+|+|+|supported||
|SORT.SPECIAL|CETAB[0x00C0]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SOUND.NOTE|CETAB[0x0109]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SOUND.PLAY|CETAB[0x010A]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|SPELLING|CETAB[0x00FE]|+|+|+|partial|Spelling/proofing command is acknowledged with stable no-op success; proofing UI and dictionaries are not modeled.|
|SPELLING.CHECK|FTAB[0x0104] argc=3|+|+|+|partial|Spelling/proofing command is acknowledged with stable no-op success; proofing UI and dictionaries are not modeled.|
|SPLIT|CETAB[0x0089]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|SQRT|FTAB[0x0014] argc=1|+|+||supported||
|SQRTPI|FTAB[0x01A0] argc=1|+|+|+|supported||
|STANDARD.FONT|CETAB[0x00BE]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|STANDARD.WIDTH|CETAB[0x01D8]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|STANDARDIZE|FTAB[0x0129] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|STDEV|FTAB[0x000C] argc=255|+|+|+|supported||
|STDEVA|FTAB[0x016E] argc=255|+|+|+|supported||
|STDEVP|FTAB[0x00C1] argc=255|+|+|+|supported||
|STDEVPA|FTAB[0x016C] argc=255|+|+|+|supported||
|STEP|FTAB[0x0055] argc=0|+|+|+|supported||
|STEYX|FTAB[0x013A] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|STYLE|CETAB[0x002C]|+|+|+|partial|Formatting/style command is acknowledged with stable no-op success; visual formatting state is not mutated.|
|SUBSCRIBE.TO|CETAB[0x00DA]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|SUBSTITUTE|FTAB[0x0078] argc=4|+|+|+|supported||
|SUBTOTAL|FTAB[0x0158] argc=255|+|+|+|supported||
|SUBTOTAL.CREATE|CETAB[0x018E]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SUBTOTAL.REMOVE|CETAB[0x018F]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|SUM|FTAB[0x0004] argc=255|+|+|+|supported||
|SUMIF|FTAB[0x0159] argc=3|+|+|+|supported||
|SUMIFS|FTAB[0x01E2] argc=129|+|+|+|supported||
|SUMMARY.INFO|CETAB[0x01DA]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|SUMPRODUCT|FTAB[0x00E4] argc=255|+|+|+|supported||
|SUMSQ|FTAB[0x0141] argc=255|+|+|+|supported||
|SUMX2MY2|FTAB[0x0130] argc=2|+|+|+|supported||
|SUMX2PY2|FTAB[0x0131] argc=2|+|+|+|supported||
|SUMXMY2|FTAB[0x012F] argc=2|+|+|+|supported||
|SYD|FTAB[0x008F] argc=4|+|+|+|supported||
|T|FTAB[0x0082] argc=1|+|+||supported||
|TAB.ORDER|CETAB[0x018A]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|TABLE|CETAB[0x0029]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|TAN|FTAB[0x0011] argc=1|+|+|+|supported||
|TANH|FTAB[0x00E7] argc=1|+|+|+|supported||
|TBILLEQ|FTAB[0x01B6] argc=3|+|+|+|supported||
|TBILLPRICE|FTAB[0x01B7] argc=3|+|+|+|supported||
|TBILLYIELD|FTAB[0x01B8] argc=3|+|+|+|supported||
|TDIST|FTAB[0x012D] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|TERMINATE|FTAB[0x00B3] argc=1|+|+|+|partial|DDE call shape is represented with deterministic placeholder results; no DDE server conversation is opened.|
|TEXT|FTAB[0x0030] argc=2|+|+|+|supported||
|TEXT.BOX|FTAB[0x00F3] argc=4|+|+|+|supported||
|TEXT.TO.COLUMNS|CETAB[0x01A6]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|TEXTREF|FTAB[0x0093] argc=2|+|+|+|supported||
|THAIDAYOFWEEK|FTAB[0x0171] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|THAIDIGIT|FTAB[0x0172] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|THAIMONTHOFYEAR|FTAB[0x0173] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|THAINUMSOUND|FTAB[0x0174] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|THAINUMSTRING|FTAB[0x0175] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|THAISTRINGLENGTH|FTAB[0x0176] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|THAIYEAR|FTAB[0x017A] argc=1|+|+|+|partial|Thai-language helper returns the local Excel macro-sheet unavailable/error value in the lightweight evaluator; Thai locale semantics are not modeled.|
|TIME|FTAB[0x0042] argc=3|+|+|+|supported||
|TIMEVALUE|FTAB[0x008D] argc=1|+|+|+|supported||
|TINV|FTAB[0x014C] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|TODAY|FTAB[0x00DD] argc=0|+|+|+|partial|Uses deterministic environment emulation defaults or configured overrides instead of live Excel/OS state.|
|TRACER.CLEAR|CETAB[0x01AF]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|TRACER.DISPLAY|CETAB[0x01A9]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|TRACER.ERROR|CETAB[0x01B0]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|TRACER.NAVIGATE|CETAB[0x01AE]|+|+|+|partial|Data/query/pivot/scenario command is acknowledged with stable no-op success; external data and pivot backends are not modeled.|
|TRANSPOSE|FTAB[0x0053] argc=1|+|+|+|supported||
|TRAVERSE.NOTES|CETAB[0x0224]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|TREND|FTAB[0x0032] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|TRIM|FTAB[0x0076] argc=1|+|+|+|supported||
|TRIMMEAN|FTAB[0x014B] argc=2|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|TRUE|FTAB[0x0022] argc=0|+|+|+|supported||
|TRUNC|FTAB[0x00C5] argc=2|+|+||supported||
|TTEST|FTAB[0x013C] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|TYPE|FTAB[0x0056] argc=1|+|+|+|supported||
|UNDO|CETAB[0x0030]|+|+|+|partial|Menu/toolbar/tool command is acknowledged with stable no-op success; Excel command-bar state is not modeled.|
|UNGROUP|CETAB[0x00CE]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|UNGROUP.SHEETS|CETAB[0x018D]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|UNHIDE|CETAB[0x005E]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|UNICODE||+|+|+|supported||
|UNLOCKED.NEXT|CETAB[0x006A]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|UNLOCKED.PREV|CETAB[0x006B]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|UNPROTECT.REVISIONS|CETAB[0x026D]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|UNREGISTER|FTAB[0x00C9] argc=1|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|UPDATE.LINK|CETAB[0x00C9]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|UPPER|FTAB[0x0071] argc=1|+|+|+|supported||
|USDOLLAR|FTAB[0x00CC] argc=2|+|+|+|supported||
|USER|FTAB[0x00FF] argc=255|+|+|+|supported||
|VALUE|FTAB[0x0021] argc=1|+|+|+|supported||
|VAR|FTAB[0x002E] argc=255|+|+|+|supported||
|VARA|FTAB[0x016F] argc=255|+|+|+|supported||
|VARP|FTAB[0x00C2] argc=255|+|+|+|supported||
|VARPA|FTAB[0x016D] argc=255|+|+|+|supported||
|VBA.INSERT.FILE|CETAB[0x0148]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|VBA.MAKE.ADDIN|CETAB[0x01DE]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|VBA.PROCEDURE.DEFINITION|CETAB[0x014A]|+|+|+|partial|VBA project metadata lookup returns a deterministic no-backend error; VBA source/project inspection is not modeled here.|
|VBAACTIVATE|CETAB[0x0144]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|VDB|FTAB[0x00DE] argc=7|+|+|+|supported||
|VIEW.3D|CETAB[0x00C5]|+|+|+|partial|Chart/graph command is acknowledged with stable no-op success; chart object state and rendering are not modeled.|
|VIEW.DEFINE|CETAB[0x01EE]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|VIEW.DELETE|CETAB[0x01EF]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|VIEW.GET|FTAB[0x0165] argc=2||+|+|partial|Host introspection uses deterministic defaults observed in generated fixtures; no live UI/workbook backend is modeled.|
|VIEW.SHOW|CETAB[0x01ED]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|VLINE|CETAB[0x0070]|+|+|+|partial|Object/form/dialog UI command is acknowledged with stable no-op success; host UI object state is not modeled.|
|VLOOKUP|FTAB[0x0066] argc=4|+|+|+|supported||
|VOLATILE|FTAB[0x00ED] argc=1|+|+|+|supported||
|VPAGE|CETAB[0x0072]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|VSCROLL|CETAB[0x0074]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WAIT|CETAB[0x0095]|+|+|+|supported||
|WEB.PUBLISH|CETAB[0x028D]|+|+|+|partial|Print/mail/publish/save side-effect command is acknowledged with stable no-op success; no host I/O or user workflow is performed.|
|WEEKDAY|FTAB[0x0046] argc=2|+|+|+|supported||
|WEEKNUM|FTAB[0x01D1] argc=2|+|+|+|supported||
|WEIBULL|FTAB[0x012E] argc=4|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|
|WHILE|FTAB[0x00AC] argc=1|+|+|+|supported||
|WINDOW.MAXIMIZE|CETAB[0x00A4]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|WINDOW.MINIMIZE|CETAB[0x0104]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WINDOW.MOVE|CETAB[0x000E]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WINDOW.RESTORE|CETAB[0x00A3]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|WINDOW.SIZE|CETAB[0x000D]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|WINDOW.TITLE|FTAB[0x0107] argc=1|+|+|+|supported||
|WINDOWS|FTAB[0x005B] argc=2|+|+|+|supported||
|WORKBOOK.ACTIVATE|CETAB[0x0124]|+|+||supported||
|WORKBOOK.ADD|CETAB[0x0119]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.COPY|CETAB[0x011B]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.DELETE|CETAB[0x0181]|+|+|+|supported||
|WORKBOOK.HIDE|CETAB[0x017F]|+|+|+|supported||
|WORKBOOK.INSERT|CETAB[0x0162]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.MOVE|CETAB[0x011A]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.NAME|CETAB[0x0182]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.NEW|CETAB[0x012E]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.NEXT|CETAB[0x019D]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.OPTIONS|CETAB[0x011C]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.PREV|CETAB[0x019E]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.PROTECT|CETAB[0x01A1]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.SCROLL|CETAB[0x019C]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.SELECT|CETAB[0x0123]|+|+|+|supported||
|WORKBOOK.TAB.SPLIT|CETAB[0x019F]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKBOOK.UNHIDE|CETAB[0x0180]|+|+||supported||
|WORKDAY|FTAB[0x01D7] argc=3|+|+|+|supported||
|WORKGROUP|CETAB[0x00C7]|+|+|+|partial|Excel/OS side effect is represented as a traceable lightweight result; no UI, printer, add-in, or workbook host state is changed.|
|WORKGROUP.OPTIONS|CETAB[0x01E1]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|WORKSPACE|CETAB[0x005F]|+|+|+|partial|Window/view/workbook navigation command is acknowledged with stable no-op success; live workbook/window state is not mutated.|
|XIRR|FTAB[0x01AD] argc=3|+|+|+|supported||
|XNPV|FTAB[0x01AE] argc=3|+|+|+|supported||
|YEAR|FTAB[0x0045] argc=1|+|+|+|supported||
|YEARFRAC|FTAB[0x01C3] argc=3|+|+|+|supported||
|YIELD|FTAB[0x01BA] argc=7|+|+|+|supported||
|YIELDDISC|FTAB[0x01B5] argc=5|+|+|+|supported||
|YIELDMAT|FTAB[0x01B0] argc=6|+|+|+|supported||
|ZOOM|CETAB[0x0100]|+|+|+|supported||
|ZTEST|FTAB[0x0144] argc=3|+|+|+|partial|Statistical implementation targets documented scalar/range behavior used by fixtures; edge-case parity with Excel numeric algorithms needs broader oracle coverage.|

