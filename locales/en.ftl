# StatCraft English Localization Catalog

# Application Header & Menus
app-title = StatCraft

# Common Menu Status & Badges
menu-badge-dev = [dev]
menu-item-in-dev-tooltip = In development (planned in Roadmap)
menu-item-requires-dataset = Requires an open dataset
menu-overflow = »
caption-minimize = Minimize
caption-maximize = Maximize
caption-restore = Restore
caption-close = Close

# 1. File Menu
menu-file = File
menu-file-new = New
menu-file-new-project = New Project
menu-file-new-dataset = New Dataset
menu-file-new-syntax = Syntax File
menu-file-open-project = Open Project...
menu-file-open-data = Open Data...
menu-file-open-syntax = Open Syntax...
menu-file-open-csv = Open CSV...
menu-file-import-data = Import Data
menu-file-import-spss = SPSS Data File (*.sav, *.zsav)...
menu-file-import-csv = Text / Delimited File (*.csv, *.tsv)...
menu-file-import-excel = Excel Spreadsheet (*.xlsx)...
menu-file-recent = Recent Files
menu-file-recent-empty = (No recent files)
menu-file-recent-clear = Clear Recent Files List
menu-file-save = Save Project
menu-file-save-as = Save Project As...
menu-file-save-data-as = Save Data As...
menu-file-save-syntax-as = Save Syntax As...
menu-file-export = Export
menu-file-export-output = Export Output Report...
menu-file-export-data = Export Data to CSV / Excel...
menu-file-close-project = Close Project
menu-file-exit = Exit

# 2. Edit Menu
menu-edit = Edit
menu-edit-undo = Undo
menu-edit-redo = Redo
menu-edit-cut = Cut
menu-edit-copy = Copy
menu-edit-copy-names = Copy with Variable Names
menu-edit-paste = Paste
menu-edit-clear = Clear
menu-edit-find = Find...
menu-edit-replace = Replace...
menu-edit-goto-case = Go to Case...
menu-edit-goto-var = Go to Variable...
menu-edit-insert-case = Insert Case
menu-edit-insert-var = Insert Variable
menu-edit-preferences = Preferences...

# 3. View Menu
menu-view = View
menu-view-data = Data View
menu-view-variables = Variable View
menu-view-output = Output Viewer
menu-view-status-bar = Status Bar
menu-view-toolbars = Toolbars
menu-view-value-labels = Value Labels
menu-view-grid-lines = Grid Lines
menu-view-zoom-in = Zoom In
menu-view-zoom-out = Zoom Out
menu-view-zoom-reset = Reset Zoom
menu-view-theme = Theme
menu-view-theme-light = Classic Light
menu-view-theme-dark = Dark Pro
menu-view-theme-system = System Auto
menu-view-language = Language

lang-name-en = English
lang-name-ru = Russian

# 4. Data Menu
menu-data = Data
menu-data-sort-cases = Sort Cases...
dialog-sort-cases-title = Sort Cases
dialog-sort-cases-sort-by = Sort by:
dialog-sort-cases-order-group = Sort Order
dialog-sort-cases-order-ascending = Ascending
dialog-sort-cases-order-descending = Descending
dialog-sort-cases-move-up = Move Up
dialog-sort-cases-move-down = Move Down
menu-data-sort-vars = Sort Variables...
dialog-sort-variables-title = Sort Variables
dialog-sort-vars-attribute-group = Sort By
sort-attr-name = Name
sort-attr-type = Type
sort-attr-label = Label
sort-attr-measure = Measurement Level
sort-attr-role = Role
sort-attr-align = Alignment
sort-attr-width = Width
sort-attr-decimals = Decimals
output-sort-variables-executed = Sorted variables by { $attribute } ({ $direction }).
menu-data-transpose = Transpose...
dialog-transpose-title = Transpose
dialog-transpose-variables = Variable(s):
dialog-transpose-name-var = Name Variable:
output-transpose-executed = Transposed data matrix ({ $rows } rows, { $cols } columns).
menu-data-merge-files = Merge Files
menu-data-merge-cases = Add Cases...
menu-data-merge-vars = Add Variables...
dialog-merge-cases-title = Add Cases
dialog-merge-vars-title = Add Variables
dialog-merge-source-group = Source Data
dialog-merge-source-open-dataset = An open dataset:
dialog-merge-source-external-file = An external data file:
dialog-merge-browse-btn = Browse...
dialog-merge-select-file = Select file
dialog-merge-unpaired-vars = Unpaired Variables:
dialog-merge-new-active-vars = Variables in New Active Dataset:
dialog-merge-excluded-vars = Excluded Variables:
dialog-merge-key-vars = Key Variables:
dialog-merge-indicate-source = Indicate case source as variable:
dialog-merge-source-var-name = Variable name
dialog-merge-rename-btn = Rename...
dialog-merge-pair-btn = Pair
dialog-merge-move-to-keys-btn = Key ->
dialog-merge-method-group = Merge Method
dialog-merge-method-1to1 = One-to-one match by key values
dialog-merge-method-table = One-to-many lookup table match
dialog-merge-method-seq = Sequential match by case order
dialog-merge-sort-keys = Sort cases by key variables before merging
dialog-merge-error-no-source = Please select a valid secondary dataset or file.
dialog-merge-error-no-keys = Keyed merge requires at least one key variable.
output-merge-cases-executed = Merged cases ({ $rows } rows, { $cols } columns).
output-merge-vars-executed = Merged variables ({ $rows } rows, { $cols } columns).
status-merge-cases-executed = Added cases from external dataset. Total rows: { $rows }, columns: { $cols }.
status-merge-vars-executed = Added variables from external dataset. Total rows: { $rows }, columns: { $cols }.
menu-data-restructure = Restructure...
menu-data-aggregate = Aggregate...
menu-data-split-file = Split File...
menu-data-filter = Select Cases...
menu-data-weight-cases = Weight Cases...

# 5. Transform Menu
menu-transform = Transform
menu-transform-compute = Compute Variable...
menu-transform-shift = Shift Values (Lead / Lag)...
menu-transform-recode = Recode
menu-transform-recode-diff = Recode into Different Variables...
menu-transform-recode-same = Recode into Same Variables...
menu-transform-auto-recode = Automatic Recode...
menu-transform-dummy = Create Dummy Variables...
menu-transform-visual-binning = Visual Binning...
menu-transform-optimal-binning = Optimal Binning...
menu-transform-adp = Prepare Data for Modeling (ADP)...
menu-transform-rank-cases = Rank Cases...
menu-transform-date-time = Date and Time Wizard...
menu-transform-time-series = Create Time Series...
menu-transform-missing-values = Replace Missing Values...
menu-transform-random-seed = Set Random Number Seed...
menu-transform-count-values = Count Values within Cases...
menu-transform-programmability = Programmability Transformations...

# 6. Analyze Menu
menu-analyze = Analyze
menu-analyze-reports = Reports
menu-analyze-reports-codebook = Codebook...
menu-analyze-reports-case-summaries = Case Summaries...
menu-analyze-descriptive-stats = Descriptive Statistics
menu-analyze-frequencies = Frequencies...
menu-analyze-descriptives = Descriptives...
menu-analyze-explore = Explore...
menu-analyze-crosstabs = Crosstabs...
menu-analyze-turf = TURF Analysis...
menu-analyze-ratio = Ratio...
menu-analyze-compare-means = Compare Means
menu-analyze-ttest = Independent-Samples T-Test...
menu-analyze-ttest-one-sample = One-Sample T Test...
menu-analyze-ttest-indep = Independent-Samples T Test...
menu-analyze-ttest-paired = Paired-Samples T Test...
menu-analyze-anova-oneway = One-Way ANOVA...
menu-analyze-glm = General Linear Model
menu-analyze-glm-univariate = Univariate (ANCOVA)...
menu-analyze-glm-multivariate = Multivariate (MANOVA)...
menu-analyze-glm-repeated = Repeated Measures...
menu-analyze-correlate = Correlate
menu-analyze-correlate-bivariate = Bivariate...
menu-analyze-correlate-partial = Partial...
menu-analyze-regression = Regression
menu-analyze-regression-linear = Linear...
menu-analyze-regression-binary = Binary Logistic...
menu-analyze-regression-multinomial = Multinomial Logistic...
menu-analyze-regression-curve = Curve Estimation...
menu-analyze-regression-theil-sen = Theil-Sen...
menu-analyze-nonparametric = Nonparametric Tests
menu-analyze-nonparam-two-indep = Two Independent Samples...
menu-analyze-nonparam-k-indep = K Independent Samples...
menu-analyze-nonparam-independent = Independent Samples (Mann-Whitney / Kruskal-Wallis)...
menu-analyze-nonparam-related = Related Samples (Wilcoxon / Friedman)...
menu-analyze-dimension = Dimension Reduction & Classify
menu-analyze-factor = Factor Analysis / PCA...
menu-analyze-cluster = Cluster Analysis (K-Means / Hierarchical)...
menu-analyze-scale = Scale
menu-analyze-reliability = Reliability Analysis (Cronbach's Alpha)...
menu-analyze-survival = Survival
menu-analyze-survival-life-tables = Life Tables...
menu-analyze-survival-kaplan-meier = Kaplan-Meier...
menu-analyze-survival-cox = Cox Regression...

# 7. Direct Marketing Menu
menu-direct-marketing = Direct Marketing
menu-dm-rfm = RFM Analysis (Recency, Frequency, Monetary)...
menu-dm-cluster = Cluster Analysis for Segmentation...
menu-dm-profile = Profile Potential Contacts...
menu-dm-control-package = Control Package Test (A/B Test)...
menu-dm-response-rate = Postal Code Response Rate...

# 8. Graphs Menu
menu-graphs = Graphs
menu-graphs-chart-builder = Chart Builder...
menu-graphs-legacy = Legacy Dialogs
menu-graphs-bar = Bar Chart...
menu-graphs-line = Line Chart...
menu-graphs-pie = Pie Chart...
menu-graphs-boxplot = Boxplot...
menu-graphs-error-bar = Error Bar...
menu-graphs-scatter = Scatter / Dot Plot...
menu-graphs-histogram = Histogram...
menu-graphs-pyramid = Population Pyramid...

# 9. Utilities Menu
menu-utilities = Utilities
menu-utilities-variables = Variables / Quick Inspector...
menu-utilities-oms = Variable Sets (Define & Use)...
menu-utilities-comments = Data File Comments...
menu-utilities-codebook = Codebook Generator...

# 10. Extensions Menu
menu-extensions = Extensions
menu-extensions-hub = Extension Hub...
menu-extensions-install = Install Local Extension (.scpl)...
menu-extensions-dialog-builder = Custom Dialog Builder...
menu-extensions-mcp-bridge = AI MCP Hub & Socket Bridge...
menu-extensions-scripting = Python & R Bridge Settings...

# 11. Window Menu
menu-window = Window
menu-window-reset-layout = Reset Workspace Layout
menu-window-presets = Layout Presets
menu-window-preset-split = Analytical Split View
menu-window-preset-classic = Classic SPSS Maximize
menu-window-preset-syntax = Syntax & Data Split
menu-window-data-editor = Data View
menu-window-variable-view = Variable View
menu-window-output-viewer = Output Viewer
menu-window-syntax-editor = Syntax Editor
menu-window-ai-copilot = AI Copilot Console
menu-window-minimize-all = Minimize All

# 12. Help Menu
menu-help = Help
menu-help-coach = Statistics Coach & AI Guide...
menu-help-algorithms = Algorithm Reference...
menu-help-syntax = Syntax Reference...
menu-help-sample-data = Sample Datasets
menu-help-sample-iris = Fisher's Iris
menu-help-sample-trial = Clinical Trial (Blood Pressure)
menu-help-sample-survey = Customer Survey
menu-help-check-updates = Check for Updates...
menu-help-about = About StatCraft...

# Variable View Headers
header-row = Row
header-name = Name
header-type = Type
header-width = Width
header-decimals = Decimals
header-label = Label
header-values = Values
header-missing = Missing
header-columns = Columns
header-align = Align
header-measure = Measure
header-role = Role

# Measure Levels
measure-scale = Scale
measure-ordinal = Ordinal
measure-nominal = Nominal

# Data Types
type-numeric = Numeric
type-comma = Comma
type-dot = Dot
type-scientific = Scientific notation
type-date = Date
type-dollar = Dollar
type-custom-currency = Custom currency
type-string = String
type-restricted-numeric = Restricted numeric

# Alignments
align-left = Left
align-right = Right
align-center = Center

# Roles
role-input = Input
role-target = Target
role-both = Both
role-none = None
role-partition = Partition
role-split = Split

# Toolbar & Status
status-ready = Ready
status-error = Error
status-rows-count = Rows: { $count }
status-cols-count = Variables: { $count }
status-cell-edited = Cell ({ $row }, { $col }) updated.
status-new-dataset-created = New dataset created.
status-new-syntax-created = New syntax editor created.
status-syntax-opened = Syntax opened: { $name }
status-syntax-saved = Syntax saved: { $name }
syntax-open = Open .sps
syntax-save = Save .sps
syntax-run-all = Run All
syntax-run-selection = Run Selection
syntax-clear = Clear
syntax-batch-success = Syntax executed successfully: { $count } commands.
syntax-batch-error = Syntax error: { $error }
status-new-project-created = New project created.
status-data-exported = Data exported successfully to { $path }
status-output-exported = Output exported successfully to { $path }
dialog-export-data-title = Export Data
dialog-export-output-title = Export Output Report
filter-csv-comma = Comma-Separated Values (*.csv)
filter-csv-semicolon = Semicolon-Separated Values (*.csv)
filter-tsv = Tab-Delimited Values (*.tsv, *.txt)
filter-html = Web Page / HTML Document (*.html, *.htm)
filter-txt = Text Document (*.txt)
filter-tsv-bundle = All Tables TSV Bundle (*.tsv)
toolbar-toggle-labels = Toggle Labels
toolbar-open = Open Data Document (Ctrl+O)
toolbar-save = Save This Document (Ctrl+S)
toolbar-print = Print (Ctrl+P)
toolbar-recall-dialogs = Recall Recently Used Dialogs
toolbar-undo = Undo (Ctrl+Z)
toolbar-redo = Redo (Ctrl+Y)
toolbar-goto-case = Go to Case...
toolbar-goto-var = Go to Variable...
toolbar-var-info = Variables...
toolbar-find = Find in Data (Ctrl+F)
toolbar-insert-case = Insert Case
toolbar-insert-var = Insert Variable
toolbar-split-file = Split File...
toolbar-select-cases = Select Cases...
toolbar-weight-cases = Weight Cases...
toolbar-value-labels = Value Labels (1/A)
toolbar-descriptives = Descriptives...
toolbar-frequencies = Frequencies...
menu-view-toolbar-top = Top Toolbar
menu-view-toolbar-left = Left Toolbar
menu-view-toolbar-hidden = Hide Toolbar

# Dialogs & Output
dialog-open-csv-title = Select CSV or TSV Dataset
dialog-open-excel-title = Select Excel Spreadsheet (*.xlsx, *.xls, *.ods)
dialog-open-spss-title = Select SPSS Data File (*.sav, *.zsav)
output-title = Output Viewer
output-log = Log
output-table = Report
output-generic-title = Command Execution
output-dataset-imported = Dataset imported successfully: { $name } ({ $rows } rows, { $cols } variables).
output-no-analysis = No analysis has been performed yet. Choose a procedure from the Analyze menu.

# Descriptives Dialog & Procedure
dialog-descriptives-title = Descriptives
dialog-variables-source = Variables:
dialog-variables-target = Variable(s):
dialog-stats-options = Options...
dialog-btn-ok = OK
dialog-btn-paste = Paste
dialog-btn-reset = Reset
dialog-btn-cancel = Cancel
dialog-btn-continue = Continue
dialog-btn-options = Options...
dialog-btn-statistics = Statistics...
dialog-btn-charts = Charts...
dialog-btn-format = Format...
dialog-btn-style = Style...
dialog-btn-bootstrap = Bootstrap...
dialog-btn-add = Add
dialog-btn-change = Change
dialog-btn-remove = Remove
dialog-btn-define-groups = Define Groups...
dialog-desc-options-title = Descriptives: Options
dialog-desc-save-standardized = Save standardized values as variables
dialog-desc-group-dispersion = Dispersion
dialog-desc-group-distribution = Distribution
dialog-desc-group-display-order = Display Order
dialog-desc-order-variable-list = Variable list
dialog-desc-order-alphabetic = Alphabetic
dialog-desc-order-ascending-means = Ascending means
dialog-desc-order-descending-means = Descending means
dialog-freq-statistics-title = Frequencies: Statistics
dialog-btn-move-right = >
dialog-btn-move-left = <

stat-mean = Mean
stat-std-dev = Std. deviation
stat-variance = Variance
stat-min = Minimum
stat-max = Maximum
stat-range = Range
stat-se-mean = S.E. mean
stat-skewness = Skewness
stat-kurtosis = Kurtosis

output-descriptives-title = Descriptive Statistics
output-descriptives-table = Descriptive Statistics
output-descriptives-executed = Descriptives executed for { $count } variable(s).
output-col-variable = Variable
output-col-n = N
output-col-range = Range
output-col-min = Minimum
output-col-max = Maximum
output-col-sum = Sum
output-col-mean = Mean
output-col-se-mean = S.E. Mean
output-col-std = Std. Deviation
output-col-var = Variance
output-col-median = Median
output-col-skew = Skewness
output-col-se-skew = SE Skewness
output-col-kurt = Kurtosis
output-col-se-kurt = SE Kurtosis
output-col-statistic = Statistic
output-table-valid-n = Valid N (listwise)
output-valid-n-listwise = Valid N (listwise)

# Frequencies Procedure & Dialog
dialog-frequencies-title = Frequencies
dialog-frequencies-display-tables = Display frequency tables
dialog-freq-apa-tables = Create APA style tables
dialog-freq-group-percentiles = Percentile Values
dialog-freq-group-central = Central Tendency
dialog-freq-group-dispersion = Dispersion
dialog-freq-group-distribution = Distribution
dialog-freq-group-midpoints = Values are group midpoints
dialog-freq-cutpoints-prefix = Cut points for:
dialog-freq-cutpoints-suffix = equal groups
dialog-freq-percentiles = Percentiles:
dialog-freq-stat-median = Median
stat-quartiles = Quartiles
stat-mode = Mode
stat-sum = Sum

# Frequencies Charts Subdialog
dialog-freq-charts-title = Frequencies: Charts
dialog-freq-charts-type-group = Chart Type
dialog-freq-charts-type-none = None
dialog-freq-charts-type-bar = Bar charts
dialog-freq-charts-type-pie = Pie charts
dialog-freq-charts-type-histogram = Histograms:
dialog-freq-charts-histogram-normal = Show normal curve on histogram
dialog-freq-charts-values-group = Chart Values
dialog-freq-charts-values-freq = Frequencies
dialog-freq-charts-values-percent = Percentages

# Frequencies Format Subdialog
dialog-freq-format-title = Frequencies: Format
dialog-freq-format-order-group = Order by
dialog-freq-format-order-asc-values = Ascending values
dialog-freq-format-order-desc-values = Descending values
dialog-freq-format-order-asc-counts = Ascending counts
dialog-freq-format-order-desc-counts = Descending counts
dialog-freq-format-multivars-group = Multiple variables
dialog-freq-format-multivars-compare = Compare variables
dialog-freq-format-multivars-variable = Organize output by variables
dialog-freq-format-suppress-checkbox = Suppress tables with many categories
dialog-freq-format-max-categories = Maximum number of categories:
output-frequencies = Frequencies
output-frequencies-title = Frequency Table: { $name }
output-frequencies-table = Frequencies Table
output-freq-table-suppressed-note = The frequency table for variable { $name } is not displayed because the number of categories exceeds the specified limit.
output-frequencies-charts = Charts
output-frequencies-executed = Frequencies executed for { $count } variable(s).
output-chart-bar = Bar Chart
output-chart-pie = Pie Chart
output-chart-histogram = Histogram
chart-mean = Mean
chart-std-dev = Std. Dev.
chart-n = N
chart-frequency = Frequency
chart-percent = Percent
chart-no-data = No data to display
output-col-value = Value
output-col-frequency = Frequency
output-col-percent = Percent
output-col-valid-percent = Valid Percent
output-col-cum-percent = Cumulative Percent
output-row-total-valid = Total Valid
output-row-system-missing = System Missing
output-row-total = Total
output-stats-title = Statistics
output-stats-row-valid = Valid
output-stats-row-missing = Missing
output-stats-row-mean = Mean
output-stats-row-se-mean = Std. Error of Mean
output-stats-row-median = Median
output-stats-row-mode = Mode
output-stats-row-std-dev = Std. Deviation
output-stats-row-variance = Variance
output-stats-row-skewness = Skewness
output-stats-row-se-skewness = Std. Error of Skewness
output-stats-row-kurtosis = Kurtosis
output-stats-row-se-kurtosis = Std. Error of Kurtosis
output-stats-row-range = Range
output-stats-row-min = Minimum
output-stats-row-max = Maximum
output-stats-row-sum = Sum
output-stats-row-percentiles = Percentiles
output-freq-mode-footnote = a. Multiple modes exist. The smallest value is shown.
stat-q1 = 25th (Q1)
stat-median = 50th (Median)
stat-q3 = 75th (Q3)
stat-quartiles-title = Percentiles

# Value Labels Dialog
dialog-value-labels-title = Value Labels: { $name }
dialog-value-labels-value = Value:
dialog-value-labels-label = Label:
dialog-value-labels-btn-add = Add
dialog-value-labels-btn-change = Change
dialog-value-labels-btn-remove = Remove
dialog-value-labels-list-title = Assigned Labels:
dialog-btn-close = Close

# Missing Values Dialog
dialog-missing-values-title = Missing Values: { $name }
dialog-missing-none = No missing values
dialog-missing-discrete = Discrete missing values
dialog-missing-range = Range plus one optional discrete value
dialog-missing-low = Low:
dialog-missing-high = High:
dialog-missing-discrete-extra = Discrete value:

# Variable View & Data View Summaries
values-none = None
values-count = { $count } labels
missing-none = None
missing-discrete-count = { $count } discrete
missing-range-summary = Range { $low } - { $high }

# Variable Type Dialog
dialog-var-type-title = Variable Type: { $name }
dialog-var-type-width = Width:
dialog-var-type-decimals = Decimal Places:
dialog-var-type-characters = Characters:
dialog-var-type-date-format = Date format:
dialog-var-type-currency = Currency:
dialog-btn-help = Help

# Context Menus & Actions
menu-insert-variable = Insert Variable
menu-delete-variable = Clear / Delete Variable
menu-insert-case = Insert Case
menu-delete-case = Delete Case
variable-new-placeholder = New variable...

# Output Viewer & Outline
output-outline-root = Output
output-outline-log = Log
output-outline-notes = Notes
output-outline-title = Title
output-outline-warnings = Warnings
output-notes-active-dataset = Active Dataset: { $name }
output-notes-n-cases = Number of Cases: { $count }
output-notes-missing-handling = Missing Values: { $rule }
output-toolbar-clear = Clear All
output-toolbar-expand-all = Expand All
output-toolbar-collapse-all = Collapse All
output-menu-copy-tsv = Copy Table (TSV)
output-menu-copied = Copied (TSV)
output-menu-delete = Delete
output-copied-toast = Table copied to clipboard (TSV)
output-dataset-imported-title = Dataset Imported
output-dataset-summary = Dataset Summary
output-syntax-title = Syntax
output-notes-title = Notes
output-warning-title = Warning
output-missing-exclude-listwise = Exclude cases listwise
output-missing-user-and-sys = User-defined and system-missing treated as missing
output-missing-none-detected = None
output-menu-copy-text = Copy as Text
output-menu-copy-selected = Copy Selected
output-notes-timestamp = Executed At: { $time }
output-notes-variables = Number of Variables: { $count }
output-log-executed-at = Executed At: { $time }
output-root = Output
output-log-syntax = Log
output-notes = Notes
output-warnings = Warnings
output-btn-clear-all = Clear All
output-btn-expand-all = Expand All
output-btn-collapse-all = Collapse All
output-notes-dataset = Dataset: { $name }
output-notes-rows = Cases: { $count }

# One-Sample T Test Dialog & Output
dialog-ttest-onesample-title = One-Sample T Test
dialog-ttest-test-variables = Test Variable(s):
dialog-ttest-test-value = Test Value:
dialog-ttest-ci-percentage = Confidence Interval (%):
output-ttest-onesample-title = One-Sample T Test
output-ttest-executed = One-Sample T Test executed for { $count } variable(s).
output-ttest-stats-title = One-Sample Statistics
output-ttest-test-title = One-Sample Test (Test Value = { $val })
output-col-t = t
output-col-df = df
output-col-sig-2tailed = Sig. (2-tailed)
output-col-mean-diff = Mean Difference
output-col-ci-lower = Lower
output-col-ci-upper = Upper
output-col-ci-header = { $level }% Confidence Interval of the Difference

# Independent-Samples T Test Dialog & Output
dialog-ttest-indep-title = Independent-Samples T Test
dialog-ttest-indep-grouping-var = Grouping Variable:
dialog-ttest-indep-define-groups-btn = Define Groups...
dialog-ttest-indep-define-groups-title = Define Groups
dialog-ttest-indep-group1 = Group 1:
dialog-ttest-indep-group2 = Group 2:
dialog-ttest-indep-continue = Continue
output-ttest-indep-title = Independent Samples Test
output-ttest-indep-executed = Independent-Samples T Test executed for { $count } variable(s).
output-ttest-group-stats-title = Group Statistics
output-ttest-indep-test-title = Independent Samples Test
output-ttest-indep-levene-title = Levene's Test for Equality of Variances
output-ttest-indep-t-title = t-test for Equality of Means
output-col-levene-f = F
output-col-levene-sig = Sig.
output-col-se-diff = Std. Error Difference
output-row-equal-var-assumed = Equal variances assumed
output-row-equal-var-not-assumed = Equal variances not assumed
output-col-group = Group
output-col-variances-assumed = Variances
output-quartiles-title = Percentiles: { $name }

# Paired-Samples T Test Dialog & Output
dialog-ttest-paired-title = Paired-Samples T Test
dialog-ttest-paired-current-selections = Current Selections:
dialog-ttest-paired-var1 = Variable 1:
dialog-ttest-paired-var2 = Variable 2:
dialog-ttest-paired-pairs-list = Paired Variables:
dialog-ttest-paired-pair-prefix = Pair { $num }:
output-ttest-paired-title = Paired-Samples T Test
output-ttest-paired-executed = Paired-Samples T Test executed for { $count } pair(s).
output-ttest-paired-stats-title = Paired Samples Statistics
output-ttest-paired-corr-title = Paired Samples Correlations
output-ttest-paired-test-title = Paired Samples Test
output-ttest-paired-diff-super = Paired Differences
output-col-pair = Pair
output-col-correlation = Correlation
output-col-sig = Sig.

# One-Way ANOVA Dialog & Output
dialog-anova-oneway-title = One-Way ANOVA
dialog-anova-dependent-list = Dependent List:
dialog-anova-factor = Factor:
dialog-anova-options-title = Options
dialog-anova-descriptives = Descriptives
dialog-anova-homogeneity = Homogeneity of variance test
dialog-anova-ci-level = Confidence Interval:
output-anova-title = ANOVA
output-anova-descriptives-title = Descriptives
output-anova-homogeneity-title = Test of Homogeneity of Variances
output-anova-executed = One-Way ANOVA executed for { $count } variable(s).
output-col-between-groups = Between Groups
output-col-within-groups = Within Groups
output-col-total = Total
output-col-sum-of-squares = Sum of Squares
output-col-mean-square = Mean Square
output-col-f = F
output-col-levene-statistic = Levene Statistic
output-col-df1 = df1
output-col-df2 = df2
output-col-std-error = Std. Error
status-anova-executed = One-Way ANOVA executed for { $count } variable(s).

# Crosstabs Dialog & Output
dialog-crosstabs-title = Crosstabs
dialog-crosstabs-rows = Row(s):
dialog-crosstabs-cols = Column(s):
dialog-crosstabs-btn-exact = Exact...
dialog-crosstabs-btn-cells = Cells...
dialog-crosstabs-btn-statistics = Statistics...
dialog-crosstabs-layer-title = Layer { $current } of { $total }
dialog-crosstabs-layer-prev = Previous
dialog-crosstabs-layer-next = Next
dialog-crosstabs-display-layers = Display layer variables in table layers
dialog-crosstabs-clustered-bar = Display clustered bar charts
dialog-crosstabs-suppress-tables = Suppress tables
dialog-crosstabs-exact-title = Exact Tests
dialog-crosstabs-exact-asymp = Asymptotic only
dialog-crosstabs-exact-mc = Monte Carlo
dialog-crosstabs-exact-conf-level = Confidence level:
dialog-crosstabs-exact-samples = Number of samples:
dialog-crosstabs-exact-exact = Exact
dialog-crosstabs-exact-time-limit = Time limit per test:
dialog-crosstabs-exact-minutes = minutes
dialog-crosstabs-exact-note-mc = Note: Monte Carlo estimates exact p-values by sampling.
dialog-crosstabs-exact-note-time = Note: Exact computation may take longer for large tables.
dialog-crosstabs-format-title = Crosstabs: Table Format
dialog-crosstabs-format-row-order = Row order
dialog-crosstabs-format-asc = Ascending
dialog-crosstabs-format-desc = Descending
dialog-crosstabs-cells-title = Crosstabs: Cell Display
dialog-crosstabs-group-counts = Counts
dialog-crosstabs-count-observed = Observed
dialog-crosstabs-count-expected = Expected
dialog-crosstabs-count-hide-small = Hide small counts
dialog-crosstabs-count-less-than = Less than
dialog-crosstabs-count-residuals = Residuals
dialog-crosstabs-group-percentages = Percentages
dialog-crosstabs-pct-row = Row
dialog-crosstabs-pct-column = Column
dialog-crosstabs-pct-total = Total
dialog-crosstabs-group-residuals = Residuals
dialog-crosstabs-resid-unstd = Unstandardized
dialog-crosstabs-resid-std = Standardized
dialog-crosstabs-resid-adj = Adjusted standardized
dialog-crosstabs-apa-style = Create APA style table
dialog-crosstabs-group-ztest = z-test
dialog-crosstabs-ztest-compare = Compare column proportions
dialog-crosstabs-ztest-bonferroni = Adjust p-values (Bonferroni method)
dialog-crosstabs-group-weights = Noninteger Weights
dialog-crosstabs-weights-round-cell = Round cell counts
dialog-crosstabs-weights-trunc-cell = Truncate cell counts
dialog-crosstabs-weights-round-case = Round case weights
dialog-crosstabs-weights-trunc-case = Truncate case weights
dialog-crosstabs-weights-no-adjust = No adjustment
dialog-crosstabs-stats-title = Crosstabs: Statistics
dialog-crosstabs-stat-chisq = Chi-square
dialog-crosstabs-stat-correlations = Correlations
dialog-crosstabs-stats-nominal = Nominal
dialog-crosstabs-stat-contingency = Contingency coefficient
dialog-crosstabs-stat-phi-cramer = Phi and Cramer's V
dialog-crosstabs-stat-lambda = Lambda
dialog-crosstabs-stat-uncertainty = Uncertainty coefficient
dialog-crosstabs-stats-nom-interval = Nominal by Interval
dialog-crosstabs-stat-eta = Eta
dialog-crosstabs-stats-ordinal = Ordinal
dialog-crosstabs-stat-gamma = Gamma
dialog-crosstabs-stat-somers-d = Somers' d
dialog-crosstabs-stat-tau-b = Kendall's tau-b
dialog-crosstabs-stat-tau-c = Kendall's tau-c
dialog-crosstabs-stat-kappa = Kappa
dialog-crosstabs-stat-risk = Risk
dialog-crosstabs-stat-mcnemar = McNemar
dialog-crosstabs-stat-cmh = Cochran's and Mantel-Haenszel statistics
dialog-crosstabs-stat-cmh-or = Test common odds ratio equals:

output-crosstabs-title = Crosstabs
output-crosstabs-executed = Crosstabs executed for { $count } table(s).
output-crosstabs-summary-title = Case Processing Summary
output-crosstabs-table-title = { $row } * { $col } Crosstabulation
output-crosstabs-chisq-title = Chi-Square Tests
output-crosstabs-symmetric-title = Symmetric Measures
output-crosstabs-cases = Cases
output-crosstabs-valid = Valid
output-crosstabs-missing = Missing
output-crosstabs-total = Total
output-crosstabs-count = Count
output-crosstabs-expected-count = Expected Count
output-crosstabs-pct-within-row = % within { $var }
output-crosstabs-pct-within-col = % within { $var }
output-crosstabs-pct-of-total = % of Total
output-crosstabs-residual = Residual
output-crosstabs-value = Value
output-crosstabs-df = df
output-crosstabs-asymp-sig = Asymptotic Significance (2-sided)
output-crosstabs-exact-sig = Exact Significance (2-sided)
output-crosstabs-approx-sig = Approximate Significance
output-crosstabs-pearson-chisq = Pearson Chi-Square
output-crosstabs-continuity-corr = Continuity Correction
output-crosstabs-likelihood-ratio = Likelihood Ratio
output-crosstabs-fisher-exact = Fisher's Exact Test
output-crosstabs-n-valid-cases = N of Valid Cases
output-crosstabs-nominal-by-nominal = Nominal by Nominal
output-crosstabs-phi = Phi
output-crosstabs-cramer-v = Cramer's V
output-crosstabs-std-residual = Standardized Residual
output-crosstabs-adj-residual = Adjusted Residual
output-crosstabs-ztest-footnote = Each subscript letter denotes a subset of { $var } categories whose column proportions do not differ significantly from each other at the .05 level.
output-crosstabs-mc-sig = Monte Carlo Sig. (2-sided)
output-crosstabs-mc-ci-lower = MC CI Lower
output-crosstabs-mc-ci-upper = MC CI Upper
output-crosstabs-directional-title = Directional Measures
output-crosstabs-direction = Direction
output-crosstabs-category = Category
output-crosstabs-measure = Measure
output-crosstabs-asymp-se = Asymptotic Standard Error
output-crosstabs-approx-t = Approximate T
output-crosstabs-risk-title = Risk Estimate
output-crosstabs-ci-lower = 95% CI Lower
output-crosstabs-ci-upper = 95% CI Upper
output-crosstabs-mcnemar-title = McNemar Test
output-crosstabs-homogeneity-title = Tests of Homogeneity of the Odds Ratio
output-crosstabs-cmh-title = Tests of Conditional Independence
output-crosstabs-common-or-title = Mantel-Haenszel Common Odds Ratio Estimate
output-crosstabs-ln-se = ln(Estimate) Std. Error
output-crosstabs-stat = Statistic
output-crosstabs-chart-title = Clustered Bar Chart: { $row } by { $col }
output-crosstabs-layer = Layer
output-crosstabs-suppressed-note = Crosstabulation table suppressed (/NOTABLES).

# Bivariate Correlations Dialog & Output
dialog-correlations-title = Bivariate Correlations
dialog-correlations-vars = Variables:
dialog-correlations-coeff-group = Correlation Coefficients
dialog-correlations-pearson = Pearson
dialog-correlations-kendall = Kendall's tau-b
dialog-correlations-spearman = Spearman
dialog-correlations-sig-test-group = Test of Significance
dialog-correlations-two-tailed = Two-tailed
dialog-correlations-one-tailed = One-tailed
dialog-correlations-flag-sig = Flag significant correlations
dialog-correlations-btn-options = Options...
dialog-correlations-options-title = Bivariate Correlations: Options
dialog-correlations-stats-group = Statistics
dialog-correlations-stat-means = Means and standard deviations
dialog-correlations-stat-cov = Cross-product deviations and covariances
dialog-correlations-missing-group = Missing Values
dialog-correlations-missing-pairwise = Exclude cases pairwise
dialog-correlations-missing-listwise = Exclude cases listwise

output-correlations-title = Correlations
output-correlations-nonpar-title = Nonparametric Correlations
output-correlations-executed = Correlations executed for { $count } variable(s).
output-correlations-table-title = Correlations
output-correlations-descriptives-title = Descriptive Statistics
output-correlations-pearson-r = Pearson Correlation
output-correlations-sig-2tailed = Sig. (2-tailed)
output-correlations-sig-1tailed = Sig. (1-tailed)
output-correlations-ss-cross = Cross-product deviations
output-correlations-covariance = Covariance
output-correlations-n = N
output-correlations-kendall-tau = Kendall's tau_b
output-correlations-spearman-rho = Spearman's rho
output-correlations-footnote-sig05-2t = *. Correlation is significant at the 0.05 level (2-tailed).
output-correlations-footnote-sig01-2t = **. Correlation is significant at the 0.01 level (2-tailed).
output-correlations-footnote-sig05-1t = *. Correlation is significant at the 0.05 level (1-tailed).
output-correlations-footnote-sig01-1t = **. Correlation is significant at the 0.01 level (1-tailed).

# Two Independent Samples (Mann-Whitney U) Dialog
dialog-npar-two-indep-title = Two-Independent-Samples Tests
dialog-npar-test-variables = Test Variable List:
dialog-npar-grouping-var = Grouping Variable:
dialog-npar-define-groups-btn = Define Groups...
dialog-npar-define-groups-title = Two Independent Samples: Define Groups
dialog-npar-group1 = Group 1:
dialog-npar-group2 = Group 2:
dialog-npar-test-type = Test Type
dialog-npar-test-mann-whitney = Mann-Whitney U
dialog-npar-test-wilcoxon = Wilcoxon W
dialog-npar-test-ks = Kolmogorov-Smirnov Z

# Two Independent Samples Output Tables
output-npar-mann-whitney-title = NPar Tests: Mann-Whitney Test
output-npar-mann-whitney-executed = Mann-Whitney U test executed for { $count } variable(s).
output-npar-ranks-title = Ranks
output-npar-test-stats-title = Test Statistics
output-col-mean-rank = Mean Rank
output-col-sum-ranks = Sum of Ranks
output-row-mann-whitney-u = Mann-Whitney U
output-row-wilcoxon-w = Wilcoxon W
output-row-z = Z
output-row-asymp-sig = Asymp. Sig. (2-tailed)
output-row-grouping-var = Grouping Variable

# Two Related Samples (Wilcoxon Signed Ranks / Sign Test) Dialog
dialog-npar-two-related-title = Two-Related-Samples Tests
dialog-npar-related-test-pairs = Test Pairs:
dialog-npar-related-current-selections = Current Selections
dialog-npar-related-var1 = Variable 1
dialog-npar-related-var2 = Variable 2
dialog-npar-related-wilcoxon = Wilcoxon
dialog-npar-related-sign = Sign

# Two Related Samples Output Tables
output-npar-related-title = NPar Tests: Wilcoxon / Sign Test
output-npar-related-executed = Two-related-samples tests executed for { $count } pair(s).
output-npar-ranks-negative = Negative Ranks
output-npar-ranks-positive = Positive Ranks
output-npar-ranks-ties = Ties
output-npar-footnote-wilcoxon = Wilcoxon Signed Ranks Test
output-npar-footnote-based-negative = Based on negative ranks.
output-npar-footnote-based-positive = Based on positive ranks.
output-npar-sign-frequencies = Frequencies
output-npar-sign-negative-diff = Negative Differences
output-npar-sign-positive-diff = Positive Differences
output-npar-sign-ties = Ties
output-npar-exact-sig-2tailed = Exact Sig. (2-tailed)
output-npar-footnote-sign = Sign Test

# Tests for Several Independent Samples (Kruskal-Wallis H) Dialog
dialog-npar-k-indep-title = Tests for Several Independent Samples
dialog-npar-define-range-btn = Define Range...
dialog-npar-define-range-title = Several Independent Samples: Define Range
dialog-npar-range-group-box = Range for Grouping Variable
dialog-npar-range-min = Minimum:
dialog-npar-range-max = Maximum:
dialog-npar-test-kruskal-wallis = Kruskal-Wallis H

# Several Independent Samples Output Tables
output-npar-kruskal-title = NPar Tests: Kruskal-Wallis Test
output-npar-kruskal-executed = Kruskal-Wallis test executed for { $count } variable(s).
output-row-kruskal-wallis-h = Kruskal-Wallis H
output-row-df = df
output-footnote-kruskal-a = a. Kruskal Wallis Test

# Compute Variable Dialog & Transform
dialog-compute-title = Compute Variable
dialog-compute-target-var = Target Variable:
dialog-compute-type-label = Type & Label...
dialog-compute-label = Label:
dialog-compute-expression = Numeric Expression:
dialog-compute-func-group = Function group:
dialog-compute-functions = Functions and Special Variables:
dialog-compute-group-all = All
dialog-compute-group-arithmetic = Arithmetic
dialog-compute-group-statistical = Statistical
output-compute-executed = Compute Variable '{ $target }' executed successfully ({ $rows } cases).

# Shift Values Dialog
dialog-shift-title = Shift Values (Lead / Lag)
dialog-shift-source-var = Source Variable:
dialog-shift-target-var = Target Variable Name:
dialog-shift-target-label = Variable Label (optional):
dialog-shift-direction-group = Shift Direction
dialog-shift-direction-lag = Lag (previous cases / down)
dialog-shift-direction-lead = Lead (subsequent cases / up)
dialog-shift-step = Number of steps:
dialog-shift-error-source-required = Please select a source variable.
dialog-shift-error-target-invalid = Please enter a valid target variable name.
output-shift-executed = Shift Values '{ $target }' executed successfully ({ $rows } cases).

# Rank Cases Dialog
dialog-rank-title = Rank Cases
dialog-rank-variables = Variables:
dialog-rank-direction-group = Assign Rank 1 to
dialog-rank-direction-smallest = Smallest value
dialog-rank-direction-largest = Largest value
dialog-rank-ties-group = Ties
dialog-rank-ties-button = Ties...
dialog-rank-ties-title = Rank Cases: Ties
dialog-rank-ties-mean = Mean
dialog-rank-ties-low = Low
dialog-rank-ties-high = High
dialog-rank-types-button = Rank Types...
dialog-rank-types-title = Rank Cases: Types
dialog-rank-type-simple = Rank
dialog-rank-type-fractional = Fractional rank
dialog-rank-type-percent = Fractional rank as percent
dialog-rank-type-ntiles = Ntiles
dialog-rank-ntiles-groups = Groups:
dialog-rank-type-blom = Blom normal score
dialog-rank-type-tukey = Tukey normal score
dialog-rank-type-rankit = Rankit normal score
dialog-rank-type-vw = Van der Waerden normal score
output-rank-executed = Rank Cases created { $count } variable(s) for { $rows } cases.

# Recode Variables Dialog & Transform
dialog-recode-diff-title = Recode into Different Variables
dialog-recode-same-title = Recode into Same Variables
dialog-recode-vars-output-vars = Numeric Variable -> Output Variable:
dialog-recode-output-var-group = Output Variable
dialog-recode-output-name = Name:
dialog-recode-output-label = Label:
dialog-recode-btn-change = Change
dialog-recode-btn-old-new = Old and New Values...
dialog-recode-vars-list = Variables:
dialog-recode-old-new-title = Recode: Old and New Values
dialog-recode-old-val-group = Old Value
dialog-recode-new-val-group = New Value
dialog-recode-old-val = Value:
dialog-recode-old-sysmis = System-missing
dialog-recode-old-missing = System- or user-missing
dialog-recode-old-range = Range:
dialog-recode-through = through
dialog-recode-old-range-lowest = Range, LOWEST through value:
dialog-recode-old-range-highest = Range, value through HIGHEST:
dialog-recode-old-all-other = All other values
dialog-recode-new-val = Value:
dialog-recode-new-sysmis = System-missing
dialog-recode-new-copy = Copy old value(s)
dialog-recode-btn-add = Add
dialog-recode-btn-remove = Remove
dialog-recode-old-new-mappings-title = Old -> New:
output-recode-executed = Recode executed successfully for { $count } variable(s).
output-autorecode-executed = Automatic recode executed successfully for { $count } variable(s).
dialog-autorecode-title = Automatic Recode
dialog-autorecode-variables = Variables -> New Name:
dialog-autorecode-new-name = New Name:
dialog-autorecode-change = Change Name
dialog-autorecode-order-group = Recode Starting from
dialog-autorecode-order-lowest = Lowest value
dialog-autorecode-order-highest = Highest value
output-sort-cases-executed = Sorted cases by { $count } variable(s).
output-select-cases-executed = Select cases executed ({ $mode }).
output-split-file-executed = Split file executed ({ $mode }, { $count } variable(s)).
status-filter-on = Filter: ON ({ $var })
status-split-file-on = Split File: ON ({ $vars })

dialog-select-cases-title = Select Cases
dialog-select-cases-select-group = Select
dialog-select-cases-all = All cases
dialog-select-cases-if = If condition is satisfied
dialog-select-cases-if-btn = If...
dialog-select-cases-condition-label = Condition
dialog-select-cases-use-filter-var = Use filter variable:
dialog-select-cases-none = none
dialog-select-cases-unselected-group = Unselected Cases Are
dialog-select-cases-action-filter = Filtered
dialog-select-cases-action-delete = Deleted
dialog-select-cases-condition-title = Select Cases: If Condition
dialog-select-cases-enter-condition = Enter condition expression:
dialog-select-cases-condition-hint = e.g. age >= 18 & salary > 30000
dialog-select-cases-keypad = Calculator & Logical Operators:

dialog-split-file-title = Split File
dialog-split-mode-off = Analyze all cases, do not create groups
dialog-split-mode-compare = Compare groups
dialog-split-mode-separate = Organize output by groups
dialog-split-groups-based-on = Groups Based on:
dialog-split-sort-group = Sort Order
dialog-split-sort-by-variables = Sort the file by grouping variables
dialog-split-file-already-sorted = File is already sorted

# Weight Cases
dialog-weight-cases-title = Weight Cases
dialog-weight-do-not-weight = Do not weight cases
dialog-weight-cases-by = Weight cases by
dialog-weight-frequency-var = Frequency Variable:
dialog-weight-current-status = Current Status
dialog-weight-status-off = Do not weight cases
dialog-weight-status-on = Weight cases by { $var }
status-weight-on = Weight: ON ({ $var })
status-weight-executed = Weight cases: { $var }
status-weight-off-executed = Weight cases turned off


# Linear Regression Dialog
dialog-regression-linear-title = Linear Regression
dialog-regression-statistics-title = Linear Regression: Statistics
dialog-regression-group-regression-coeffs = Regression Coefficients
dialog-regression-stat-collinearity = Collinearity diagnostics
dialog-regression-group-confidence-intervals = Confidence Intervals
dialog-regression-label-ci-level = Level:
dialog-regression-label-dependent = Dependent:
dialog-regression-label-independents = Independent(s):
dialog-regression-placeholder-dep = Select dependent variable
dialog-regression-label-method = Method:
dialog-regression-method-enter = Enter
dialog-regression-btn-statistics = Statistics...

# Linear Regression Output
output-regression-title = Regression
output-regression-table-title = Linear Regression
output-col-model = Model
output-regression-variables-title = Variables Entered/Removed
output-regression-vars-entered = Variables Entered
output-regression-vars-removed = Variables Removed
output-regression-method = Method
output-regression-none = None
output-regression-dep-var-note = Dependent Variable
output-regression-all-vars-note = All requested variables entered.
output-regression-model-summary-title = Model Summary
output-regression-col-r = R
output-regression-col-r-sq = R Square
output-regression-col-adj-r-sq = Adjusted R Square
output-regression-col-se-est = Std. Error of the Estimate
output-regression-predictors-note = Predictors
output-regression-constant = (Constant)
output-regression-anova-title = ANOVA
output-regression-row-regression = Regression
output-regression-row-residual = Residual
output-regression-coeffs-title = Coefficients
output-regression-col-b = B
output-regression-col-se = Std. Error
output-regression-col-beta = Beta
output-regression-col-tol = Tolerance
output-regression-col-vif = VIF
output-regression-executed = Linear regression computed for {$dep} with {$count} predictor(s)


# Reliability Analysis Dialog
dialog-reliability-title = Reliability Analysis
dialog-reliability-stats-title = Reliability Analysis: Statistics
dialog-reliability-items = Items:
dialog-reliability-btn-stats = Statistics...
dialog-reliability-model-label = Model:
dialog-reliability-model-alpha = Alpha
dialog-reliability-scale-label = Scale label:
dialog-reliability-descriptives-for-group = Descriptives for
dialog-reliability-stat-item = Item
dialog-reliability-stat-scale = Scale
dialog-reliability-stat-scale-if-deleted = Scale if item deleted

# Reliability Analysis Output
output-reliability-title = Reliability Analysis
output-reliability-table-title = Scale Reliability Statistics
output-reliability-case-processing-title = Case Processing Summary
output-col-cases = Cases
output-col-item = Item
output-col-variance = Variance
output-col-std-dev = Std. Deviation
output-reliability-row-valid = Valid
output-reliability-row-excluded = Excluded
output-reliability-listwise-note = Listwise deletion based on all variables in the procedure.
output-reliability-stats-title = Reliability Statistics
output-reliability-col-alpha = Cronbach's Alpha
output-reliability-col-alpha-std = Cronbach's Alpha Based on Standardized Items
output-reliability-col-n-items = N of Items
output-reliability-item-stats-title = Item Statistics
output-reliability-item-total-stats-title = Item-Total Statistics
output-reliability-col-mean-if-del = Scale Mean if Item Deleted
output-reliability-col-var-if-del = Scale Variance if Item Deleted
output-reliability-col-corr-r = Corrected Item-Total Correlation
output-reliability-col-alpha-if-del = Cronbach's Alpha if Item Deleted
output-reliability-scale-stats-title = Scale Statistics
output-reliability-executed = Reliability analysis computed for {$scale} ({$count} item(s))

# Factor Analysis Dialog
dialog-factor-title = Factor Analysis
dialog-factor-descriptives-title = Factor Analysis: Descriptives
dialog-factor-correlation-matrix-group = Correlation Matrix
dialog-factor-kmo-and-bartlett = KMO and Bartlett's test of sphericity
dialog-factor-extraction-title = Factor Analysis: Extraction
dialog-factor-method-group = Method
dialog-factor-method-pca = Principal components
dialog-factor-extract-group = Extract
dialog-factor-based-on-eigen = Based on eigenvalue >
dialog-factor-number-of-factors = Fixed number of factors:
dialog-factor-variables-label = Variables:
dialog-factor-descriptives-btn = Descriptives...
dialog-factor-extraction-btn = Extraction...

# Factor Analysis Output
output-factor-title = Factor Analysis
output-factor-table-title = Factor Analysis Results
output-factor-kmo-title = KMO and Bartlett's Test
output-factor-kmo-measure-col = Kaiser-Meyer-Olkin Measure of Sampling Adequacy.
output-factor-value-col = Value
output-factor-kmo-stat = Kaiser-Meyer-Olkin Measure of Sampling Adequacy
output-factor-bartlett-approx-chi = Bartlett's Test Approx. Chi-Square
output-factor-bartlett-df = df
output-factor-bartlett-sig = Sig.
output-factor-communalities-title = Communalities
output-factor-variable-col = Variable
output-factor-initial-col = Initial
output-factor-extraction-col = Extraction
output-factor-total-variance-title = Total Variance Explained
output-factor-component-col = Component
output-factor-initial-total-col = Initial Total
output-factor-initial-pct-col = % of Variance
output-factor-initial-cum-col = Cumulative %
output-factor-extract-total-col = Extraction Total
output-factor-extract-pct-col = % of Variance
output-factor-extract-cum-col = Cumulative %
output-factor-component-matrix-title = Component Matrix
output-factor-comp-col = Component
output-factor-executed = Factor analysis computed for {$count} case(s), {$factors} component(s) extracted

# Means Breakdown
menu-analyze-means = Means...
dialog-means-title = Means
dialog-means-dependent-list = Dependent List:
dialog-means-independent-list = Layer 1 of 1 / Independent List:
dialog-means-options-title = Means: Options
dialog-means-statistics-group = Statistics
dialog-means-statistics-anova-group = Statistics for First Layer
dialog-means-stat-mean = Mean
dialog-means-stat-count = Number of Cases
dialog-means-stat-stddev = Standard Deviation
dialog-means-stat-variance = Variance
dialog-means-stat-median = Median
dialog-means-stat-min = Minimum
dialog-means-stat-max = Maximum
dialog-means-stat-anova = Anova table and eta

output-means-title = Means
output-means-report-title = Report
output-means-case-summary-title = Case Processing Summary
output-means-association-title = Measures of Association
output-col-included-n = Included N
output-col-included-pct = Included %
output-col-excluded-n = Excluded N
output-col-excluded-pct = Excluded %
output-col-total-n = Total N
output-col-total-pct = Total %
output-means-executed = Means breakdown computed for {$tables} table(s), {$cases} case(s)

# Confirm Save Dialog
dialog-confirm-save-title = Unsaved Changes
dialog-confirm-save-message = Save changes before continuing?
dialog-confirm-save-btn-save = Save
dialog-confirm-save-btn-dont-save = Don't Save
dialog-confirm-save-btn-cancel = Cancel

# Project and Data Save / Open
status-project-saved = Project saved successfully: { $path }
status-project-opened = Opened project { $name } ({ $rows } cases, { $cols } variables)
status-data-saved = Data saved successfully: { $path }
status-no-dataset-to-save = No active dataset to save

dialog-save-project-title = Save Project
dialog-open-project-title = Open StatCraft Project
dialog-save-data-title = Save Data As
dialog-open-data-title = Open Data File
dialog-filter-all-data = All Supported Data (*.stc, *.sav, *.zsav, *.csv, *.tsv, *.txt, *.xlsx, *.xls)
dialog-filter-spss = SPSS Statistics Data (*.sav, *.zsav)
dialog-filter-stc = StatCraft Project (*.stc)
dialog-filter-csv = CSV Data (*.csv, *.tsv, *.txt)
dialog-open-syntax-title = Open SPSS Syntax File
dialog-save-syntax-title = Save SPSS Syntax File
dialog-filter-sps = SPSS Syntax Files (*.sps, *.txt)

# Dummy Variables Dialog
dialog-dummy-title = Create Dummy Variables
dialog-dummy-source-vars = Categorical Variables:
dialog-dummy-root-prefix = Root Name / Prefix:
dialog-dummy-omit-reference = Omit reference category (k - 1 dummies)
dialog-dummy-error-empty-vars = Select at least one variable.
status-dummies-executed = Created { $count } dummy variable(s)

# Count Values within Cases Dialog & Transform
dialog-count-title = Count Occurrences of Values within Cases
dialog-count-target-var = Target Variable:
dialog-count-target-label = Target Label:
dialog-count-variables = Variables:
dialog-count-define-values = Define Values...
dialog-count-values-title = Count Values within Cases: Values to Count
dialog-count-values-to-count = Values to Count:
dialog-count-val-value = Value:
dialog-count-val-sysmis = System-missing
dialog-count-val-range = Range:
dialog-count-val-range-lowest = Range, LOWEST through value:
dialog-count-val-range-highest = Range, value through HIGHEST:
dialog-count-through = through
dialog-count-btn-add = Add
dialog-count-btn-change = Change
dialog-count-btn-remove = Remove
output-count-executed = Count Values '{ $target }' executed successfully across { $variables } variables ({ $rows } cases).

# Set Random Number Seed
dialog-seed-title = Set Random Number Seed
dialog-seed-mode-random = Generate random initialization
dialog-seed-mode-fixed = Set fixed starting point (seed)
dialog-seed-value-label = Value (1 - 2,000,000,000):
status-random-seed-fixed = Random seed set to { $seed }
status-random-seed-random = Random number generator initialized randomly

# Create Time Series Dialog & Transform
dialog-timeseries-title = Create Time Series
dialog-timeseries-new-vars = New Variable -> Function:
dialog-timeseries-function-group = Function
dialog-timeseries-fn-diff = Differences (DIFF)
dialog-timeseries-fn-sdiff = Seasonal differences (SDIFF)
dialog-timeseries-fn-sma = Simple moving average (SMA)
dialog-timeseries-fn-csum = Cumulative sum (CSUM)
dialog-timeseries-order = Order / Span:
dialog-timeseries-change = Change
dialog-timeseries-name = Name:
dialog-timeseries-label = Label:
output-timeseries-executed = Create Time Series executed successfully ({ $count } series, { $rows } cases).

# Replace Missing Values Dialog & Transform
dialog-missing-title = Replace Missing Values
dialog-missing-new-vars = New Variable -> Method:
dialog-missing-name = Name:
dialog-missing-method-group = Method
dialog-missing-method-smean = Series mean
dialog-missing-method-nearby-mean = Mean of nearby points
dialog-missing-method-nearby-median = Median of nearby points
dialog-missing-method-linear = Linear interpolation
dialog-missing-method-trend = Linear trend at point
dialog-missing-span = Span of nearby points:
dialog-missing-change = Change
output-missing-executed = Replace Missing Values executed successfully ({ $count } series, { $rows } cases).
status-missing-executed = Replace missing values executed for { $count } variable(s)

# Visual Binning Dialog & Transform
dialog-binning-title = Visual Binning
dialog-binning-scanned-vars = Scanned Variables:
dialog-binning-binned-var = Binned Variable:
dialog-binning-make-cutpoints = Make Cutpoints...
dialog-binning-cutpoints-table = Cutpoint Grid
dialog-binning-value-label = Label
dialog-binning-high-endpoint = High Endpoint
dialog-binning-included = Included (<=)
dialog-binning-excluded = Excluded (<)
dialog-binning-name = Name:
dialog-binning-label = Label:
dialog-binning-endpoints = Upper Endpoints:
dialog-binning-endpoints-inclusive = Included (<=) - lower endpoint exclusive
dialog-binning-endpoints-exclusive = Excluded (<) - lower endpoint inclusive
dialog-binning-add-cutpoint = Add Cutpoint
dialog-binning-remove-cutpoint = Remove
dialog-binning-clear-all = Clear Cutpoints
dialog-binning-grid-bin = Bin
dialog-binning-grid-value = Value
dialog-binning-grid-high = High Endpoint
dialog-binning-grid-label = Label
dialog-binning-make-cutpoints-title = Make Cutpoints
dialog-binning-equal-width = Equal Width Intervals
dialog-binning-equal-percentiles = Equal Percentiles (based on scanned cases)
dialog-binning-stddev = Cutpoints at Standard Deviation Intervals
dialog-binning-stddev-desc = +/- 1 and +/- 2 Std. Dev.
dialog-binning-num-intervals = Number of Cutpoints:
dialog-binning-cutpoint-val = Upper bound:
dialog-binning-high = High
output-binning-executed = Visual Binning '{ $target }' created successfully ({ $rows } cases).



# Date and Time Wizard Dialog
dialog-datetime-wizard-title = Date and Time Wizard
dialog-datetime-task-group = What would you like to do?
dialog-datetime-task-extract = Extract a part of a date or time variable
dialog-datetime-task-diff = Calculate the interval between two dates
dialog-datetime-task-add = Add or subtract a duration from a date
dialog-datetime-task-construct = Convert to standardized date
dialog-datetime-part-label = Part to extract:
dialog-datetime-unit-label = Time unit:
dialog-datetime-first-date = First Date:
dialog-datetime-second-date = Second Date:
dialog-datetime-target-var = Result Variable:
dialog-datetime-target-label = Variable Label:
dialog-datetime-part-year = Year
dialog-datetime-part-month = Month
dialog-datetime-part-day = Day
dialog-datetime-part-hour = Hour
dialog-datetime-part-minute = Minute
dialog-datetime-part-second = Second
dialog-datetime-part-dayofweek = Day of week
dialog-datetime-part-quarter = Quarter
dialog-datetime-unit-years = Years
dialog-datetime-unit-months = Months
dialog-datetime-unit-weeks = Weeks
dialog-datetime-unit-days = Days
dialog-datetime-unit-hours = Hours
dialog-datetime-unit-minutes = Minutes
dialog-datetime-unit-seconds = Seconds
dialog-datetime-duration-amount = Value / Duration:
status-datetime-executed = Date and Time Wizard: created {$target}

# Optimal Binning Dialog & Transform
dialog-optbin-title = Optimal Binning
dialog-optbin-variables = Variables to Bin:
dialog-optbin-target = Guide Variable (Categorical):
dialog-optbin-options = Options
dialog-optbin-max-bins = Maximum number of bins:
dialog-optbin-prefix = Prefix for new variables:
dialog-optbin-error-target = Please select a categorical guide variable.
output-optbin-executed = Optimal Binning created { $count } variable(s).
status-optbin-executed = Optimal Binning created { $count } variable(s)


# Automated Data Preparation (ADP)
dialog-adp-title = Prepare Data for Modeling (ADP)
dialog-adp-screening-title = ADP: Data Screening & Outliers
dialog-adp-transform-title = ADP: Rescale & Categorical
dialog-adp-partition-title = ADP: Partition Data
dialog-adp-target-label = Target:
dialog-adp-inputs-label = Inputs (Predictors):
dialog-adp-group-objective = Objective
dialog-adp-group-screening = Quality Screening Filters
dialog-adp-max-missing-pct = Maximum missing values:
dialog-adp-max-category-pct = Maximum category (mode) frequency:
dialog-adp-max-unique-pct = Maximum unique values (IDs):
dialog-adp-group-outliers = Outlier Treatment
dialog-adp-outliers-none = None
dialog-adp-outliers-zscore = Standard deviation (Z-Score)
dialog-adp-outliers-iqr = Interquartile range (IQR)
dialog-adp-outliers-threshold = Cutoff threshold (sigma):
dialog-adp-outliers-multiplier = IQR multiplier:
dialog-adp-outliers-action = Outlier action:
dialog-adp-outliers-winsorize = Winsorize (capping)
dialog-adp-outliers-sysmis = Set to system-missing
dialog-adp-group-rescale = Continuous Inputs Rescaling
dialog-adp-rescale-none = No rescaling
dialog-adp-rescale-zscore = Standardize (Z-Score)
dialog-adp-rescale-minmax = Min-Max [0, 1]
dialog-adp-group-categories = Categorical Features
dialog-adp-merge-sparse-label = Merge sparse categories (< 5%) into 'Other'
dialog-adp-group-advanced = Advanced Feature Engineering
dialog-adp-bin-continuous-label = Supervised MDLP binning with respect to target
dialog-adp-interactions-label = Construct 2-way interaction cross-products
dialog-adp-partition-enable-label = Partition dataset for model validation
dialog-adp-partition-train-label = Training partition:
dialog-adp-partition-test-label = Testing partition:
dialog-adp-partition-validate-label = Validation partition:
dialog-adp-partition-seed-label = Random seed:
dialog-adp-btn-screening = Screening...
dialog-adp-btn-transform = Transform...
dialog-adp-btn-partition = Partition...

# Output Viewer ADP Tables
output-adp-title = Automated Data Preparation
output-adp-summary-title = Automated Data Preparation Summary
output-adp-summary-property = Property
output-adp-summary-value = Value
output-adp-obj-balance = Balance speed and accuracy
output-adp-obj-accuracy = Optimize accuracy
output-adp-obj-speed = Optimize speed
output-adp-obj-custom = Custom analysis
output-adp-none = None
output-adp-target-label = Target Variable
output-adp-objective-label = Objective
output-adp-total-inputs-label = Total Input Fields
output-adp-recommended-label = Recommended Fields
output-adp-screened-out-label = Screened Out Fields
output-adp-action-log-title = Action Log / Field Processing Details
output-adp-col-field = Field
output-adp-col-status = Status
output-adp-col-transformed = Transformed Field
output-adp-col-details = Processing Details
output-adp-status-excluded = Excluded
output-adp-status-recommended = Recommended
output-adp-predictive-power-title = Predictive Power / Feature Importance
output-adp-col-predictor = Predictor
output-adp-col-method = Method
output-adp-col-importance = Importance
output-adp-col-sig = Sig.
output-adp-partition-title = Partition Breakdown
output-adp-col-partition = Partition
output-adp-col-n = N
output-adp-col-pct = Percent
output-adp-partition-train = Training
output-adp-partition-test = Testing
output-adp-partition-validate = Validation
output-adp-partition-total = Total
status-adp-executed = Automated Data Preparation: processed {$total} fields ({$recommended} recommended)

# Programmability Transformations Dialog
dialog-programmability-title = Programmability Transformations
dialog-programmability-variables = Variables:
dialog-programmability-script-label = Transformation Script:
dialog-programmability-snippet-formula = + Formula
dialog-programmability-snippet-ifelse = + IF / ELSE
dialog-programmability-snippet-normalize = + Normalize
dialog-programmability-snippet-math = + Math
dialog-programmability-status-valid = Syntax is valid
dialog-programmability-rules-count = statement(s)
dialog-programmability-status-empty = Script is empty
dialog-programmability-status-error = Syntax error

# Output Viewer Programmability Tables
output-programmability-title = Programmability Transformations
output-programmability-summary-title = Script Execution Summary
output-programmability-property = Property
output-programmability-value = Value
output-programmability-prop-statements = Statements executed
output-programmability-prop-created = Created variables
output-programmability-prop-modified = Modified variables
output-programmability-prop-rows = Rows processed
output-programmability-prop-status = Execution status
output-programmability-status-ok = Success
output-programmability-none = None
output-programmability-logs-title = Execution Action Log
output-programmability-log-num = #
output-programmability-log-detail = Action Detail
output-programmability-executed = Programmability transformations completed: { $statements } statements, { $rows } rows affected.

# AI MCP & Socket Bridge
dialog-mcp-bridge-title = AI MCP Hub & Socket Bridge
dialog-mcp-bridge-status-active = Active (127.0.0.1:{ $port })
dialog-mcp-bridge-status-stopped = Stopped
dialog-mcp-bridge-status-port-busy = Port { $port } is in use by primary StatCraft instance
dialog-mcp-bridge-btn-start = Start Bridge
dialog-mcp-bridge-btn-stop = Stop Bridge
dialog-mcp-bridge-btn-retry = Retry
dialog-mcp-bridge-autostart = Launch automatically on application startup
dialog-mcp-bridge-config-title = AI Agent Connection (MCP Stdio):
dialog-mcp-bridge-copy-config = Copy MCP Config
dialog-mcp-bridge-copy-skill = Copy Agent Skill
dialog-mcp-bridge-copied = Copied to clipboard!
dialog-mcp-bridge-log-title = Bridge Activity Log (Live):
dialog-mcp-bridge-clear-log = Clear Log
dialog-mcp-bridge-log-empty = No events yet. Bridge is awaiting agent connection.

bridge-log-client-connected = { $time } [Connect] Agent connected ({ $addr })
bridge-log-client-disconnected = { $time } [Disconnect] Agent session closed ({ $addr })
bridge-log-vars-requested = { $time } [Inspect] Variable dictionary returned ({ $count } columns)
bridge-log-preview-requested = { $time } [Inspect] Data preview returned ({ $limit } rows)
bridge-log-dataset-loaded = { $time } [Data] Dataset loaded ({ $rows } rows, { $cols } columns)
bridge-log-syntax-executed = { $time } [Syntax] Syntax executed: { $cmd } ({ $count } commands)
bridge-log-note-added = { $time } [Report] Added analytical note: "{ $title }"
bridge-log-tab-switched = { $time } [UI] Switched active tab to "{ $tab }"
bridge-log-server-started = { $time } [Server] Bridge server started on { $addr }
bridge-log-server-stopped = { $time } [Server] Bridge server stopped
bridge-log-error = { $time } [Error] { $message }


# Find and Replace Dialog
dialog-find-replace-title = Find and Replace
dialog-find-tab-find = Find
dialog-find-tab-replace = Replace
dialog-find-what = Find:
dialog-find-replace-with = Replace with:
dialog-find-match-case = Match case
dialog-find-match-entire = Match entire cell
dialog-find-direction = Search Direction
dialog-find-dir-down = Down
dialog-find-dir-up = Up
dialog-find-column = Look in:
dialog-find-col-all = (All variables)
dialog-find-btn-find-next = Find Next
dialog-find-btn-replace = Replace
dialog-find-btn-replace-all = Replace All
dialog-find-btn-close = Close
dialog-find-status-not-found = Search string not found.
dialog-find-status-found = Match found at row { $row }, variable { $var }.
dialog-find-status-replaced = Replaced { $count } occurrence(s).

# Go To Dialog
dialog-goto-title = Go To
dialog-goto-tab-case = Case
dialog-goto-tab-variable = Variable
dialog-goto-case-number = Case number:
dialog-goto-case-range = (1 to { $total })
dialog-goto-var-filter = Filter:

# Edit Operations Status
status-case-inserted = Inserted case at row { $row }.
status-var-inserted = Inserted variable '{ $name }'.
status-cell-copied = Copied to clipboard.
status-cell-cut = Cut to clipboard.
status-cell-pasted = Pasted from clipboard.
status-cell-cleared = Cleared cell.


# Explore / EXAMINE
dialog-explore-title = Explore
dialog-explore-dependent-list = Dependent List:
dialog-explore-factor-list = Factor List:
dialog-explore-normality-tests = Normality plots with tests
dialog-explore-display = Display
dialog-explore-both = Both
dialog-explore-statistics = Statistics
dialog-explore-plots = Plots
dialog-explore-statistics-title = Explore: Statistics
dialog-explore-descriptives = Descriptives
dialog-explore-extremes = Outliers / Extreme Values
dialog-explore-confidence-interval = Confidence Interval for Mean:
dialog-explore-options-title = Explore: Options
dialog-explore-missing-values = Missing Values
dialog-explore-exclude-listwise = Exclude cases listwise
dialog-explore-exclude-pairwise = Exclude cases pairwise
dialog-explore-report-values = Report values
dialog-explore-label-cases-by = Label Cases by:
dialog-explore-display-group = Display
dialog-explore-display-both = Both
dialog-explore-display-stats = Statistics
dialog-explore-display-plots = Plots
dialog-explore-plots-btn = Plots...
dialog-explore-plots-title = Explore: Plots
dialog-explore-m-estimators = M-estimators
dialog-explore-percentiles = Percentiles
dialog-explore-boxplots = Boxplots
dialog-explore-boxplots-factor-together = Factor levels together
dialog-explore-boxplots-dependents-together = Dependents together
dialog-explore-boxplots-none = None
dialog-explore-descriptive-plots = Descriptive
dialog-explore-stem-and-leaf = Stem-and-leaf
dialog-explore-histogram = Histogram
dialog-explore-spread-level = Spread-vs-Level with Levene Test
dialog-explore-spread-none = None
dialog-explore-spread-power-est = Power estimation
dialog-explore-spread-transformed = Transformed
dialog-explore-spread-untransformed = Untransformed
dialog-explore-spread-power-label = Power:
dialog-explore-power-ln = Natural log
dialog-explore-power-inv-sqrt = 1/Square root
dialog-explore-power-reciprocal = Reciprocal
dialog-explore-power-sqrt = Square root
dialog-explore-power-square = Square
dialog-explore-power-cube = Cube

output-explore-title = Explore
output-explore-variable = Variable
output-explore-case-processing = Case Processing Summary
output-explore-descriptives = Descriptives
output-explore-normality = Tests of Normality
output-explore-extremes = Extreme Values
output-explore-cases = Cases
output-explore-valid = Valid
output-explore-missing = Missing
output-explore-total = Total
output-explore-percent = Percent
output-explore-statistic = Statistic
output-explore-std-error = Std. Error
output-explore-mean = Mean
output-explore-ci-95 = 95% Confidence Interval for Mean
output-explore-lower-bound = Lower Bound
output-explore-upper-bound = Upper Bound
output-explore-5-trimmed-mean = 5% Trimmed Mean
output-explore-median = Median
output-explore-variance = Variance
output-explore-std-deviation = Std. Deviation
output-explore-minimum = Minimum
output-explore-maximum = Maximum
output-explore-range = Range
output-explore-iqr = Interquartile Range
output-explore-skewness = Skewness
output-explore-kurtosis = Kurtosis
output-explore-kolmogorov-smirnov = Kolmogorov-Smirnov
output-explore-shapiro-wilk = Shapiro-Wilk
output-explore-df = df
output-explore-sig = Sig.
output-explore-lilliefors-footnote = *. This is a lower bound of the true significance.
output-explore-lilliefors-correction = a. Lilliefors Significance Correction
output-explore-highest = Highest
output-explore-lowest = Lowest
output-explore-case-number = Case Number
output-explore-case-label = Case Label
output-explore-order = Order
output-explore-value = Value
output-explore-m-estimators = M-Estimators
output-explore-huber = Huber's M-Estimator
output-explore-tukey-biweight = Tukey's Biweight
output-explore-hampel = Hampel's M-Estimator
output-explore-andrews = Andrews' Wave
output-explore-percentiles = Percentiles
output-explore-pct-wavg = Weighted Average (Definition 1)
output-explore-pct-tukey = Tukey's Hinges
output-explore-homogeneity-title = Test of Homogeneity of Variance
output-explore-levene-basis = Based on
output-explore-levene-stat = Levene Statistic
output-explore-df1 = df1
output-explore-df2 = df2
output-explore-levene-mean = Based on Mean
output-explore-levene-median = Based on Median
output-explore-levene-median-adj = Based on Median and with adjusted df
output-explore-levene-trimmed = Based on trimmed mean
output-explore-bootstrap-title = Bootstrap for Descriptives
output-explore-boxplot = Boxplot
output-explore-stem-leaf = Stem-and-Leaf Plot
output-explore-stem-freq = Frequency
output-explore-stem = Stem
output-explore-leaf = Leaf
output-explore-stem-width = Stem width
output-explore-leaf-unit = Each leaf
output-explore-normal-qq = Normal Q-Q Plot
output-explore-detrended-qq = Detrended Normal Q-Q Plot
output-explore-spread-level = Spread-vs-Level Plot
output-explore-slope = Slope
output-explore-power = Estimated Power

# Partial Correlations Dialog
dialog-partial-corr-title = Partial Correlations
dialog-partial-corr-variables = Variables:
dialog-partial-corr-controlling = Controlling for:
dialog-partial-corr-test-sig = Test of Significance
dialog-partial-corr-two-tailed = Two-tailed
dialog-partial-corr-one-tailed = One-tailed
dialog-partial-corr-zero-order = Show zero-order correlations

# Logistic Regression Dialog
dialog-logistic-regression-title = Binary Logistic Regression
dialog-logistic-dependent = Dependent:
dialog-logistic-covariates = Covariates:
dialog-logistic-placeholder-dep = Select binary dependent variable
dialog-logistic-options = Options
dialog-logistic-hosmer-lemeshow = Hosmer-Lemeshow goodness-of-fit
dialog-logistic-ci = CI for Exp(B):
dialog-logistic-cutoff = Classification cutoff:
dialog-logistic-dep-binary-ok = (binary, 2 values)
dialog-logistic-dep-not-binary-hint = ({ $count } values — 2 required)
dialog-logistic-warning-not-binary = Dependent variable has { $count } distinct values (exactly 2 required). For 3+ categories, use Multinomial Logistic Regression.
dialog-logistic-warning-insufficient = Dependent variable has insufficient data or is constant (found: { $count }).

# Multinomial Logistic Regression Dialog
dialog-multinomial-logistic-title = Multinomial Logistic Regression
dialog-multinomial-dependent = Dependent:
dialog-multinomial-factors = Factor(s):
dialog-multinomial-covariates = Covariate(s):
dialog-multinomial-dep-categories = ({ $count } categories)
dialog-multinomial-warning-insufficient = Dependent variable must have at least 2 distinct categories (found: { $count }).
dialog-multinomial-btn-ref-cat = Reference Category...
dialog-multinomial-btn-statistics = Statistics...
dialog-multinomial-ref-title = Reference Category
dialog-multinomial-ref-first = First category
dialog-multinomial-ref-last = Last category
dialog-multinomial-ref-custom = Custom value
dialog-multinomial-stats-title = Statistics
dialog-multinomial-opt-classification = Classification table
dialog-multinomial-opt-goodness-of-fit = Goodness-of-fit
dialog-multinomial-opt-lrt = Likelihood ratio tests
dialog-multinomial-opt-constant = Include constant in equation
dialog-multinomial-confidence-level = Confidence interval (%):

# Curve Estimation Dialog
dialog-curvefit-title = Curve Estimation
dialog-curvefit-dependent = Dependent:
dialog-curvefit-independent = Independent:
dialog-curvefit-placeholder-dep = Select dependent variable
dialog-curvefit-placeholder-indep = Select independent variable
dialog-curvefit-models = Models
dialog-curvefit-linear = Linear
dialog-curvefit-logarithmic = Logarithmic
dialog-curvefit-inverse = Inverse
dialog-curvefit-quadratic = Quadratic
dialog-curvefit-power = Power
dialog-curvefit-exponential = Exponential
dialog-curvefit-include-constant = Include constant in equation

# Partial Correlations Output
output-partial-corr-title = Partial Corr
output-partial-corr-table-title = Correlations
output-partial-corr-none = --none--
output-partial-corr-control-vars = Control Variables
output-partial-corr-correlation = Correlation
output-partial-corr-sig-2tailed = Sig. (2-tailed)
output-partial-corr-sig-1tailed = Sig. (1-tailed)
output-partial-corr-df = df

# Logistic Regression Output
output-logistic-title = Logistic Regression
output-logistic-table-title = Binary Logistic Regression
output-logistic-omnibus-title = Omnibus Tests of Model Coefficients
output-logistic-model-summary-title = Model Summary
output-logistic-hosmer-title = Hosmer and Lemeshow Test
output-logistic-classification-title = Classification Table
output-logistic-variables-title = Variables in the Equation
output-logistic-step = Step 1
output-logistic-step-row = Step
output-logistic-block-row = Block
output-logistic-model-row = Model
output-logistic-col-chi-square = Chi-square
output-logistic-col-df = df
output-logistic-col-sig = Sig.
output-logistic-col-2ll = -2 Log likelihood
output-logistic-col-cox-snell = Cox & Snell R Square
output-logistic-col-nagelkerke = Nagelkerke R Square
output-logistic-observed = Observed
output-logistic-predicted = Predicted
output-logistic-pct-correct = Percentage Correct
output-logistic-overall-pct = Overall Percentage
output-logistic-col-b = B
output-logistic-col-se = S.E.
output-logistic-col-wald = Wald
output-logistic-col-exp-b = Exp(B)
output-logistic-col-ci-lower = Lower
output-logistic-col-ci-upper = Upper
output-logistic-col-ci-title = 95% C.I. for EXP(B)
output-logistic-constant = Constant
output-logistic-cutoff-note = a. The cut value is { $cut }

# Multinomial Logistic Regression Output
output-multinomial-title = Multinomial Logistic Regression
output-multinomial-table-title = Multinomial Logistic Regression
output-multinomial-case-processing = Case Processing Summary
output-multinomial-marginal-percent = Marginal Percentage
output-multinomial-missing = Missing
output-multinomial-model = Model
output-multinomial-category = Category
output-multinomial-model-fitting = Model Fitting Information
output-multinomial-model-intercept = Intercept Only
output-multinomial-model-final = Final
output-multinomial-goodness-of-fit = Goodness-of-Fit
output-multinomial-pseudo-r2 = Pseudo R-Square
output-multinomial-cox-snell = Cox and Snell
output-multinomial-nagelkerke = Nagelkerke
output-multinomial-mcfadden = McFadden
output-multinomial-lrt = Likelihood Ratio Tests
output-multinomial-effect = Effect
output-multinomial-param-estimates = Parameter Estimates
output-multinomial-std-error = Std. Error
output-multinomial-wald = Wald
output-multinomial-exp-b = Exp(B)
output-multinomial-ci-lower = 95% CI Lower
output-multinomial-ci-upper = 95% CI Upper
output-multinomial-classification = Classification
output-multinomial-observed = Observed
output-multinomial-percent-correct = Percent Correct
output-multinomial-overall-percentage = Overall Percentage

# Curve Estimation Output
output-curvefit-title = Curve Estimation
output-curvefit-table-title = Model Description and Parameter Estimates
output-curvefit-model-summary-title = Model Summary and Parameter Estimates
output-curvefit-col-equation = Equation
output-curvefit-col-rsq = R Square
output-curvefit-col-f = F
output-curvefit-col-df1 = df1
output-curvefit-col-df2 = df2
output-curvefit-col-sig = Sig.
output-curvefit-col-constant = Constant
output-curvefit-col-b1 = b1
output-curvefit-col-b2 = b2
output-curvefit-dep-note = Dependent Variable: { $dep }

# Status messages
status-partial-corr-executed = Partial correlations computed for { $vars } controlling for { $controls }
status-logistic-executed = Binary logistic regression computed for { $dep } with { $count } covariate(s)
status-multinomial-executed = Multinomial logistic regression computed for { $dep } with { $count } predictor(s)
status-curvefit-executed = Curve estimation computed for { $dep } by { $indep }


# General Linear Model (GLM) Dialogs
dialog-univariate-glm-title = Univariate Analysis of Variance
dialog-multivariate-glm-title = Multivariate Analysis of Variance
dialog-repeated-glm-title = Repeated Measures Analysis of Variance
dialog-glm-dependent-var = Dependent Variable:
dialog-glm-dependent-vars = Dependent Variables:
dialog-glm-fixed-factors = Fixed Factor(s):
dialog-glm-covariates = Covariate(s):
dialog-options-group = Options
dialog-glm-intercept = Include intercept in model
dialog-glm-descriptives = Descriptive statistics
dialog-glm-homogeneity = Homogeneity tests (Levene)
dialog-glm-within-factor-name = Within-Subject Factor Name:
dialog-glm-repeated-measures-list = Repeated Measures Variables:

# General Linear Model (GLM) Output
output-glm-univariate-title = Univariate Analysis of Variance
output-glm-multivariate-title = Multivariate Analysis of Variance
output-glm-repeated-title = Repeated Measures Analysis of Variance
output-glm-between-subjects-title = Tests of Between-Subjects Effects
output-glm-multivariate-tests-title = Multivariate Tests
output-glm-within-subjects-title = Tests of Within-Subjects Effects
output-glm-mauchly-title = Mauchly's Test of Sphericity
output-glm-col-source = Source
output-glm-col-type3-ss = Type III Sum of Squares
output-glm-col-df = df
output-glm-col-ms = Mean Square
output-glm-col-f = F
output-glm-col-sig = Sig.
output-glm-col-partial-eta = Partial Eta Squared
output-glm-col-effect = Effect
output-glm-col-test-stat = Statistic
output-glm-col-value = Value
output-glm-col-hypo-df = Hypothesis df
output-glm-col-error-df = Error df
output-glm-col-mauchly-w = Mauchly's W
output-glm-col-chi-square = Approx. Chi-Square
output-glm-col-greenhouse = Greenhouse-Geisser
output-glm-col-huynh = Huynh-Feldt
output-glm-col-lower-bound = Lower-bound
output-glm-col-measure = Measure

# GLM Status messages
status-glm-univariate-executed = Univariate GLM computed for { $dep }
status-glm-multivariate-executed = Multivariate GLM (MANOVA) computed for { $count } dependent variables
status-glm-repeated-executed = Repeated measures GLM computed for factor { $factor } with { $count } measures


# Common Dialog and Output
dialog-common-variables = Variables:
output-common-df = df
output-common-f = F
output-common-sig = Sig.
output-common-se = Std. Error
output-common-time = Time
output-common-status = Status
output-common-chi-square = Chi-Square

# K-Means Cluster Analysis
dialog-kmeans-title = K-Means Cluster Analysis
dialog-kmeans-selected-variables = Variables:
dialog-kmeans-criteria = Criteria
dialog-kmeans-clusters-count = Number of Clusters:
dialog-kmeans-max-iterations = Maximum Iterations:
dialog-kmeans-convergence = Convergence Criterion:
dialog-kmeans-save = Save
dialog-kmeans-save-cluster = Cluster membership
dialog-kmeans-save-distance = Distance from cluster center
output-kmeans-title = Quick Cluster
output-kmeans-initial-centers = Initial Cluster Centers
output-kmeans-final-centers = Final Cluster Centers
output-kmeans-distances = Distances between Final Cluster Centers
output-kmeans-anova = ANOVA
output-kmeans-cluster-sizes = Number of Cases in each Cluster
output-kmeans-col-variable = Variable
output-kmeans-col-cluster = Cluster { $num }
output-kmeans-col-cluster-num = Cluster
output-kmeans-col-num-cases = Number of Cases
output-kmeans-col-percent = Percent
output-kmeans-col-cluster-ms = Cluster MS
output-kmeans-col-error-ms = Error MS
status-kmeans-executed = K-Means clustering completed ({ $clusters } clusters, { $cases } cases)

# Codebook Report
dialog-codebook-title = Codebook
dialog-codebook-selected-variables = Variables:
dialog-codebook-options = Options
dialog-codebook-include-counts = Include counts and percents
dialog-codebook-include-stats = Include summary statistics
dialog-codebook-max-categories = Maximum number of categories:
output-codebook-title = Codebook
output-codebook-var-card = Variable: { $name }
output-codebook-col-standard-attributes = Standard Attributes
output-codebook-col-value = Value
output-codebook-col-count = Count
output-codebook-col-percent = Percent
output-codebook-col-valid-percent = Valid Percent
output-codebook-lbl-name = Name
output-codebook-lbl-label = Label
output-codebook-lbl-type = Type
output-codebook-lbl-measurement = Measurement Level
output-codebook-lbl-valid = Valid Cases
output-codebook-lbl-missing = Missing Cases
output-codebook-lbl-mean = Mean
output-codebook-lbl-stddev = Std. Deviation
output-codebook-lbl-median = Median
output-codebook-lbl-quartiles = Percentiles (25, 50, 75)
status-codebook-executed = Codebook generated for { $count } variables

# Summarize Report
dialog-summarize-title = Case Summaries
dialog-summarize-variables = Variables:
dialog-summarize-grouping = Grouping Variable(s):
dialog-summarize-options = Options
dialog-summarize-display-cases = Display cases
dialog-summarize-limit-cases = Limit cases to first:
output-summarize-title = Case Summaries
output-summarize-table-title = Case Summaries Table
output-summarize-col-case-num = Case Number
output-summarize-lbl-total = Total
output-summarize-lbl-group-total = Total ({ $grp })
status-summarize-executed = Case summaries generated for { $count } cases

# Kaplan-Meier Survival Analysis
dialog-km-title = Kaplan-Meier
dialog-km-time-variable = Time Variable:
dialog-km-status-variable = Status Variable:
dialog-km-factor-variable = Factor Variable (Optional):
dialog-km-event-value-group = Event Definition
dialog-km-event-value = Single Value:
output-km-title = Kaplan-Meier Survival Analysis
output-km-case-summary = Case Processing Summary
output-km-means-medians = Means and Medians for Survival Time
output-km-log-rank-test = Overall Comparisons (Log-Rank / Mantel-Cox)
output-km-event-table = Survival Table - { $group }
output-km-col-factor = Factor / Stratum
output-km-col-total-n = Total N
output-km-col-events-n = N of Events
output-km-col-events-pct = Events %
output-km-col-censored-n = Censored N
output-km-col-censored-pct = Censored %
output-km-col-estimate = Estimate
output-km-col-mean-estimate = Mean Estimate
output-km-col-mean-se = Mean Std. Error
output-km-col-mean-lower = 95% CI Lower
output-km-col-mean-upper = 95% CI Upper
output-km-test-name = Test
output-km-cumulative-survival = Cumulative Survival
output-km-cum-events = Cum. Events
output-km-remaining = Remaining Cases
status-km-executed = Kaplan-Meier analysis completed for { $time }

# Life Tables Survival Analysis
dialog-lifetables-title = Life Tables
dialog-lifetables-time-variable = Time Variable:
dialog-lifetables-status-variable = Status Variable:
dialog-lifetables-intervals-group = Time Intervals
dialog-lifetables-event-value = Event Value:
dialog-lifetables-end-time = End Time:
dialog-lifetables-width = Interval Width:
output-lifetables-title = Life Tables
output-lifetables-table-title = Actuarial Life Table
output-lifetables-interval = Interval
output-lifetables-entering = Number Entering
output-lifetables-withdrawn = Number Withdrawn
output-lifetables-exposed = Number Exposed
output-lifetables-events = Terminal Events
output-lifetables-q = Proportion Terminating (q)
output-lifetables-cum-p = Cumulative Survival (P)
output-lifetables-hazard = Hazard Rate
status-lifetables-executed = Life tables analysis completed for { $time }

# Cox Proportional Hazards Regression (COXREG)
dialog-cox-title = Cox Regression
dialog-cox-covariates = Covariates:
dialog-cox-strata-variable = Strata (Optional):
dialog-cox-ties-group = Tie Handling Method
dialog-cox-ties-breslow = Breslow
dialog-cox-ties-efron = Efron
output-cox-title = Cox Regression
output-cox-table-title = Cox Proportional Hazards Model
output-cox-case-summary-title = Case Processing Summary
output-cox-omnibus-title = Omnibus Tests of Model Coefficients
output-cox-variables-title = Variables in the Equation
output-cox-baseline-title = Survival Table at Mean of Covariates
output-cox-survival-plot-title = Survival Function at Mean of Covariates
output-cox-baseline-cum-hazard = Baseline Cum Hazard
output-cox-baseline-survival = Baseline Survival
output-cox-survival-at-mean = Survival at Mean
output-common-stratum = Stratum
output-common-overall = Overall
status-cox-executed = Cox regression executed for time variable { $time }


# Package 3 Common Data and Table Labels
output-common-variable = Variable
output-common-valid = Valid
output-common-n = N
output-common-total = Total
output-common-value = Value
output-common-label = Label
output-common-count = Count
output-common-percent = Percent
output-common-min = Minimum
output-common-max = Maximum
output-common-mean = Mean
output-common-stddev = Std. Deviation
output-common-median = Median
output-common-group = Group
output-common-total-n = Total N
output-common-ci-lower = 95% CI Lower
output-common-ci-upper = 95% CI Upper

# Package 3 K-Means Titles & Columns
output-kmeans-table-title = K-Means Cluster Analysis
output-kmeans-distances-title = Distances between Final Cluster Centers
output-kmeans-anova-title = ANOVA Table
output-kmeans-cases-title = Number of Cases in each Cluster
output-kmeans-cluster = Cluster
output-kmeans-cluster-ms = Cluster MS
output-kmeans-error-ms = Error MS

# Package 3 Reports (Codebook & Summarize)
output-codebook-table-title = Codebook Table
output-codebook-position = Position
output-codebook-measure = Measurement
output-codebook-type = Type
output-codebook-stats-title = Scale Statistics
output-codebook-frequencies-title = Frequencies
output-summarize-case-num = Case Number

# Package 3 Survival Analysis Titles & Labels
dialog-lifetables-thru-end = Thru:
dialog-lifetables-by-width = By:
output-km-table-title = Kaplan-Meier Survival Table
output-km-case-processing-summary = Case Processing Summary
output-km-means-medians-title = Means and Medians for Survival Time
output-km-logrank-title = Overall Comparisons (Log-Rank / Mantel-Cox)
output-km-events-n = N of Events
output-km-censored-n = Censored N
output-km-censored-pct = Censored %

# Grid AutoFilter & Quick Sort
grid-filter-sort-asc = Sort Ascending
grid-filter-sort-desc = Sort Descending
grid-filter-search = Search values...
grid-filter-select-all = (Select All)
grid-filter-blanks = (Blanks)
grid-filter-apply = Apply Filter
grid-filter-clear = Clear Filter
grid-menu-filter-value = Filter by Selected Cell's Value
grid-menu-clear-filter = Clear Filter on this Column
grid-menu-copy-range = Copy Range ({ $count } cells)
grid-menu-clear-contents = Clear Contents
grid-menu-insert-case = Insert Case Above
grid-menu-delete-cases = Delete Selected Cases ({ $count })
grid-menu-clear-cases = Clear Cases Values
grid-menu-insert-variable = Insert Variable
grid-menu-autofit-col = Auto-fit Column Width
grid-integrity-num-stored-as-text = Number Stored as Text
grid-integrity-convert = Convert to Number

# Multi-File Workspace & Dataset Tabs
tab-untitled-dataset = Dataset { $id }
tab-new-dataset-tooltip = New Dataset (Ctrl+N)
tab-close-tooltip = Close Tab (Ctrl+W)
tab-unsaved-badge = Unsaved Changes
menu-file-save-project = Save Project...
menu-file-save-project-as = Save Project As...
menu-window-datasets = Open Datasets
memory-guard-title = Memory Guard Warning
memory-guard-warning = Opening selected files ({ $count } items, ~{ $size } MB) may consume significant RAM. Available in system: ~{ $free } MB.
memory-guard-continue = Open Anyway
memory-guard-cancel = Cancel

# Table Style / Conditional Formatting (Feature 019)
dialog-table-style-title = Table Style
dialog-table-style-desc-1 = Conditionally style cell background and text based on cell values. Note that no conditional styles will be applied to output tables if none of the conditions defined for tables and values are met.
dialog-table-style-desc-2 = Formatting is applied sequentially from top to bottom. Later formatting can override or modify previous formatting.
dialog-table-style-conditions-header = Conditions
dialog-table-style-col-order = #
dialog-table-style-col-table = Table
dialog-table-style-col-value = Value
dialog-table-style-col-dimension = dimension
dialog-table-style-col-condition = Condition
dialog-table-style-col-format = Format
dialog-table-style-btn-add = Add Rule
dialog-table-style-btn-duplicate = Duplicate
dialog-table-style-btn-move-up = Move Up
dialog-table-style-btn-move-down = Move Down
dialog-table-style-btn-delete = Delete
dialog-table-style-create-report = Create conditional styles report
dialog-style-report-title = Conditional Styles Report
dialog-style-report-col-table = Table
dialog-style-report-col-target = Target
dialog-style-report-col-condition = Condition
dialog-style-report-col-format = Format
dialog-style-report-col-modified = Cells Formatted
dialog-table-style-all-eligible = All eligible tables
dialog-table-style-all-cells = All data cells
dialog-table-style-target-all = All eligible tables
dialog-table-style-target-freq = Frequencies
dialog-table-style-target-stats = Statistics
dialog-table-style-val-all = All data cells
dialog-table-style-val-count = Count (N)
dialog-table-style-val-mean = Mean
dialog-table-style-val-median = Median
dialog-table-style-val-percent = Percent
dialog-table-style-dim-columns = Columns
dialog-table-style-dim-rows = Rows
dialog-table-style-dim-both = Rows and columns

dialog-table-style-condition-title = Cell Condition
dialog-cond-context-label = Value used in condition :
dialog-table-style-cond-all-values = Apply to all values of this type
dialog-table-style-cond-based-on = Based on the following conditions
dialog-cond-abs-value = Absolute value
dialog-cond-first-val = First value:
dialog-cond-second-value = Second value:
dialog-cond-count-label = Count:
dialog-table-style-cond-op-equal = Equal
dialog-table-style-cond-op-not-equal = Not equal
dialog-table-style-cond-op-less-than = Less than
dialog-table-style-cond-op-less-equal = Less than or equal
dialog-table-style-cond-op-greater-than = Greater than
dialog-table-style-cond-op-greater-equal = Greater than or equal
dialog-table-style-cond-op-between = Between
dialog-table-style-cond-op-not-between = Not between
dialog-table-style-cond-op-top-n = Top
dialog-table-style-cond-op-bottom-n = Bottom
dialog-table-style-cond-op-sysmis = System missing
dialog-table-style-cond-val-1 = First value:
dialog-table-style-cond-val-low = From:
dialog-table-style-cond-val-high = To:
dialog-table-style-cond-val-n = Count:

dialog-table-style-format-title = Table Style : Format
dialog-format-preview-header = Preview
dialog-format-use-defaults = Use defaults from tablelook
dialog-format-apply-new = Apply new formatting
dialog-format-btn-bold = B
dialog-format-btn-italic = I
dialog-format-btn-underline = U
dialog-format-label-format = Format:
dialog-format-opt-as-is = As is
dialog-format-decimals-checkbox = Change number of decimals
dialog-format-decimals-label = Decimals:
dialog-format-apply-to-label = Apply to:
dialog-format-apply-cells-only = Cells only
dialog-format-apply-entire-column = Entire column
dialog-format-apply-entire-row = Entire row
dialog-format-color-white = White
dialog-format-color-black = Black
dialog-format-color-none = No color
dialog-format-color-custom = Other...
dialog-format-color-text-tooltip = Text color
dialog-format-color-bg-tooltip = Background color
dialog-format-replace-checkbox = Replacement value
dialog-format-replace-label = New value:

# SPSS Table Style 34 Canonical Format Masks
dialog-format-mask-as-is = As is
dialog-format-mask-num-1 = ##.#
dialog-format-mask-num-sci-1 = ##.# ; ##.##E-#
dialog-format-mask-num-comma-dot = #,###.##
dialog-format-mask-num-dot-comma = #.###,##
dialog-format-mask-num-sci-2 = #.##E+##
dialog-format-mask-num-pct = ##.#%
dialog-format-mask-date-d-mmm-yy = DD-MMM-YY
dialog-format-mask-date-d-mmm-yyyy = DD-MMM-YYYY
dialog-format-mask-date-dd-mm-yy = DD/MM/YY
dialog-format-mask-date-mm-dd-yyyy = MM/DD/YYYY
dialog-format-mask-date-dd-dot-mm-dot-yy = DD.MM.YY
dialog-format-mask-date-dd-dot-mm-dot-yyyy = DD.MM.YYYY
dialog-format-mask-date-yy-mm-dd = YY/MM/DD
dialog-format-mask-date-yyyy-mm-dd = YYYY/MM/DD
dialog-format-mask-date-yyddd = YYDDD
dialog-format-mask-date-yyyyddd = YYYYDDD
dialog-format-mask-date-q-q-yy = q Q YY
dialog-format-mask-date-q-q-yyyy = q Q YYYY
dialog-format-mask-date-mmm-yy = MMM YY
dialog-format-mask-date-mmm-yyyy = MMM YYYY
dialog-format-mask-date-w-wk-yy = wk Wk YY
dialog-format-mask-date-w-wk-yyyy = wk Wk YYYY
dialog-format-mask-datetime-d-m-y-hm = DD-MM-YYYY hh:mm
dialog-format-mask-datetime-d-mmm-y-hms = DD-mmm-yyyy hh:mm:ss.##
dialog-format-mask-datetime-y-m-d-hm = yyyy-mm-dd hh:mm
dialog-format-mask-datetime-y-m-d-hms = yyyy-mm-dd hh:mm:ss.##
dialog-format-mask-duration-d-h-m = DDD.hh.mm
dialog-format-mask-duration-d-h-m-s = DDD.hh/mm.ss.##
dialog-format-mask-named-days = Monday, Tuesday...
dialog-format-mask-named-months = January, February...
dialog-format-mask-time-m-s = mm:ss.##
dialog-format-mask-time-hm = hh:mm
dialog-format-mask-time-hms = hh:mm:ss.##

dialog-table-style-font-group = Font Style
dialog-table-style-format-bold = Bold
dialog-table-style-format-italic = Italic
dialog-table-style-color-group = Colors
dialog-table-style-format-bg-color = Background color:
dialog-table-style-format-text-color = Text color:
dialog-table-style-format-color-none = Default
dialog-table-style-format-color-soft-green = Soft Green
dialog-table-style-format-color-soft-red = Soft Red
dialog-table-style-format-color-soft-yellow = Soft Yellow
dialog-table-style-format-color-soft-blue = Soft Blue
dialog-table-style-format-color-soft-gray = Soft Gray
dialog-table-style-format-color-dark-red = Dark Red
dialog-table-style-format-color-dark-blue = Dark Blue
dialog-table-style-format-color-dark-green = Dark Green
dialog-table-style-format-color-black = Black
dialog-table-style-format-reset = Reset to default formatting
dialog-table-style-format-preview = Sample:
dialog-table-style-format-preview-text = 123

dialog-table-style-fmt-none = Default
dialog-table-style-fmt-bold = Bold
dialog-table-style-fmt-italic = Italic
dialog-table-style-fmt-underline = Underline
dialog-table-style-fmt-reset = Reset

# Bootstrap Subdialog & Output
dialog-bootstrap-title = Bootstrap
dialog-bootstrap-perform = Perform bootstrapping
dialog-bootstrap-samples = Number of samples:
dialog-bootstrap-set-seed = Set seed for Mersenne Twister
dialog-bootstrap-seed-value = Seed:
dialog-bootstrap-ci-group = Confidence Intervals
dialog-bootstrap-ci-level = Level (%):
dialog-bootstrap-ci-percentile = Percentile
dialog-bootstrap-ci-bca = Bias corrected accelerated (BCa)
dialog-bootstrap-sampling-group = Sampling
dialog-bootstrap-sampling-simple = Simple
dialog-bootstrap-sampling-stratified = Stratified
dialog-bootstrap-strata-vars = Strata Variables:

output-bootstrap-specs-title = Bootstrap Specifications
output-bootstrap-spec-sampling = Sampling Method
output-bootstrap-spec-samples = Number of Samples
output-bootstrap-spec-ci-level = Confidence Interval Level
output-bootstrap-spec-ci-type = Confidence Interval Type
output-bootstrap-spec-seed = Seed
output-bootstrap-sampling-simple = Simple
output-bootstrap-sampling-stratified = Stratified ({ $vars })
output-bootstrap-ci-percentile = Percentile
output-bootstrap-ci-bca = Bias corrected accelerated (BCa)
output-bootstrap-seed-random = Random
output-bootstrap-group-header = Bootstrap
output-bootstrap-col-bias = Bias
output-bootstrap-col-se = Std. Error
output-bootstrap-col-ci-lower = { $level }% CI Lower
output-bootstrap-col-ci-upper = { $level }% CI Upper
output-bootstrap-col-statistic = Statistic




# Theil-Sen Regression
dialog-theil-sen-title = Theil-Sen Regression
dialog-theil-sen-label-independent = Independent Variable:
dialog-theil-sen-placeholder-indep = [Select independent variable]
dialog-theil-sen-btn-options = Options...
dialog-theil-sen-btn-plots = Plots...
dialog-theil-sen-btn-save = Save...
dialog-theil-sen-options-title = Theil-Sen: Options
dialog-theil-sen-options-group = Model Options
dialog-theil-sen-ci-level = Confidence level:
dialog-theil-sen-mann-kendall = Compute Mann-Kendall trend test
dialog-theil-sen-plots-title = Theil-Sen: Plots
dialog-theil-sen-plots-group = Regression Plots
dialog-theil-sen-plot-scatter = Scatter plot with Theil-Sen trend line
dialog-theil-sen-plot-residual = Residuals vs. Fitted plot
dialog-theil-sen-save-title = Theil-Sen: Save
dialog-theil-sen-save-group = Save New Variables
dialog-theil-sen-save-predicted = Predicted values (PRE_n)
dialog-theil-sen-save-residuals = Residuals (RES_n)
output-theil-sen-title = Theil-Sen Regression
output-theil-sen-table-title = Theil-Sen Summary & Estimates
output-theil-sen-summary-title = Model Summary
output-theil-sen-params-title = Parameter Estimates
output-theil-sen-col-dep = Dependent
output-theil-sen-col-indep = Independent
output-theil-sen-col-n-valid = Valid N
output-theil-sen-col-n-missing = Missing N
output-theil-sen-col-mad = MAD Residuals
output-theil-sen-col-tau = Kendall's tau
output-theil-sen-col-z = Z
output-theil-sen-col-sig = Sig.
output-theil-sen-col-param = Parameter
output-theil-sen-col-estimate = Estimate
output-theil-sen-col-ci-low = Lower
output-theil-sen-col-ci-high = Upper
output-theil-sen-constant = (Constant)
output-theil-sen-saved-vars = Saved variables
output-theil-sen-scatter-title = Scatter Plot with Theil-Sen Trend Line
output-theil-sen-residual-title = Residuals vs. Fitted
output-theil-sen-axis-fitted = Fitted
output-theil-sen-axis-residual = Residual

menu-analyze-regression-orthogonal = Orthogonal / Deming...
dialog-deming-title = Orthogonal / Deming Regression
dialog-deming-label-independent = Independent Variable:
dialog-deming-placeholder-indep = [Select independent variable]
dialog-deming-btn-options = Options...
dialog-deming-btn-plots = Plots...
dialog-deming-btn-save = Save...
dialog-deming-options-title = Orthogonal / Deming: Options
dialog-deming-options-group = Error Variance Ratio & CI
dialog-deming-mode-orthogonal = Orthogonal regression (lambda = 1.0)
dialog-deming-mode-custom = Custom Deming variance ratio (lambda)
dialog-deming-lambda-label = Lambda (sigma_y^2 / sigma_x^2):
dialog-deming-ci-level = Confidence level:
dialog-deming-plots-title = Orthogonal / Deming: Plots
dialog-deming-plots-group = Regression Plots
dialog-deming-plot-scatter = Scatter plot with Deming regression line
dialog-deming-plot-identity = Reference identity line (Y = X)
dialog-deming-plot-residual = Orthogonal residuals vs. fitted plot
dialog-deming-save-title = Orthogonal / Deming: Save
dialog-deming-save-group = Save New Variables
dialog-deming-save-predicted = Predicted values (PRE_n)
dialog-deming-save-residuals = Orthogonal residuals (RES_n)
output-deming-title = Orthogonal / Deming Regression
output-deming-table-title = Deming Regression Summary & Estimates
output-deming-summary-title = Model Summary
output-deming-params-title = Parameter Estimates (Jackknife SE)
output-deming-col-dep = Dependent
output-deming-col-indep = Independent
output-deming-col-n-valid = Valid N
output-deming-col-n-missing = Missing N
output-deming-col-lambda = Lambda
output-deming-col-orth-sd = Orth. Residual SD
output-deming-col-pearson-r = Pearson r
output-deming-col-param = Parameter
output-deming-col-estimate = Estimate
output-deming-col-se = Jackknife SE
output-deming-col-ci-low = Lower
output-deming-col-ci-high = Upper
output-deming-constant = (Constant)
output-deming-saved-vars = Saved variables
output-deming-scatter-title = Scatter Plot with Orthogonal / Deming Line
output-deming-residual-title = Orthogonal Residuals vs. Fitted
output-deming-axis-fitted = Fitted
output-deming-axis-residual = Orth. Residual

output-notes-label-created = Output Created
output-notes-label-dataset = Active Dataset
output-notes-label-cases = N of Active Cases
output-notes-label-vars = N of Variables
output-notes-session = Session

status-turf-executed = TURF analysis executed for { $count } variable(s).

# TURF Analysis Dialog
dialog-turf-title = TURF Analysis
dialog-turf-vars-source = Variables:
dialog-turf-vars-target = Variables to Analyze:
dialog-turf-max-combinations = Maximum number of variable combinations:
dialog-turf-num-to-display = Number of combinations to display:
dialog-turf-min-positive-pct = Minimum percentage of positive responses:
dialog-turf-positive-values = Positive response value(s):
dialog-turf-always-required = Number of Analyze Variables Always Required:
dialog-turf-removal-cycles = Number of times to remove best variables and rerun:
dialog-turf-reach-frequency-chart = Reach and Frequency chart
dialog-turf-show-only-max-combo = Show only results for maximum combination of variables
dialog-turf-limit-group = Limit size
dialog-turf-limit-abort = Do not run if operations count exceeds limit
dialog-turf-limit-max-ops = Maximum operations:
dialog-turf-btn-weights = Weights...
dialog-turf-btn-advanced = Advanced Selection...

# TURF Analysis: Importance Weights Subdialog
dialog-turf-weights-title = TURF Analysis: Importance Weights
dialog-turf-weights-desc = Specify weights for variables to account for relative importance.
dialog-turf-weights-group-checking = Weight Checking
dialog-turf-weights-strict-all = All variables must be listed below
dialog-turf-weights-strict-default1 = Variables not in list are assumed to have weight 1
dialog-turf-weights-spec-label = Weight specifications:
dialog-turf-weights-spec-hint = List variable names and weights in pairs separated by spaces.

# TURF Analysis: Advanced Selection Subdialog
dialog-turf-advanced-title = TURF Analysis: Advanced Selection
dialog-turf-advanced-desc = Configure heuristics for large variable sets.
dialog-turf-advanced-use-checkbox = Use advanced selection for large problems
dialog-turf-advanced-group-params = Advanced Selection Parameters
dialog-turf-advanced-auto = Automatic
dialog-turf-advanced-specify = Specify
dialog-turf-advanced-size-label = Advanced selection size:
dialog-turf-advanced-winners-label = Number of winners:

# TURF Analysis: Output Viewer
output-turf-title = TURF Analysis
output-turf-summary-title = Case & Parameter Summary
output-turf-reach-freq-title = Reach and Frequency
output-turf-reach-freq-cycle = Removal Cycle { $cycle }
output-turf-removed-vars = Removed Variables: { $vars }
output-turf-col-combo-size = Size
output-turf-col-variables = Variables
output-turf-col-reach = Reach
output-turf-col-reach-pct = % of Cases
output-turf-col-frequency = Frequency
output-turf-col-frequency-pct = % of Responses
output-turf-col-mean-responses = Mean Responses
output-turf-col-score = Weighted Score
output-turf-param-valid-n = Valid Cases
output-turf-param-positive-vals = Positive Response Values
output-turf-param-excluded-vars = Excluded Variables (< min %)
output-turf-param-none = (None)
output-turf-param-est-ops = Operations Estimate
output-turf-param-advanced-heats = Advanced Selection (Heats)
output-turf-param-removal-cycles = Removal Cycles
output-turf-param-always-required = Always Required Count
output-turf-param-yes = Yes
output-turf-param-no = No
output-turf-chart-title = Reach and Frequency by Combination Size
output-turf-chart-reach-legend = Reach (%)
output-turf-chart-freq-legend = Frequency (%)
output-turf-chart-size-axis = Combination Size
output-turf-chart-pct-axis = Percent (%)
output-turf-col-param = Parameter
output-turf-col-value = Value
output-turf-heats-detail = { $yes } (size={ $size }, winners={ $winners })

# Ratio Statistics
action-add = Add
action-change = Change
action-remove = Remove
action-browse = Browse...
dialog-ratio-title = Ratio Statistics
dialog-ratio-numerator = Numerator:
dialog-ratio-denominator = Denominator:
dialog-ratio-group-var = Group Variable:
dialog-ratio-sort-ascending = Ascending
dialog-ratio-sort-descending = Descending
dialog-ratio-sort-nosort = Nosort
dialog-ratio-display-results = Display results
dialog-ratio-save-results-group = Save results
dialog-ratio-save-results = Save to:
dialog-ratio-outfile-dataset = New dataset
dialog-ratio-outfile-file = External file
dialog-ratio-outfile-name = Dataset name:
dialog-ratio-outfile-path = File path:
dialog-ratio-statistics-title = Ratio Statistics: Statistics
dialog-ratio-central-tendency = Central Tendency
dialog-ratio-stat-median = Median
dialog-ratio-stat-mean = Mean
dialog-ratio-stat-weighted-mean = Weighted mean
dialog-ratio-stat-ci = Confidence intervals
dialog-ratio-ci-level = Level:
dialog-ratio-missing-group = Missing Values
dialog-ratio-missing-exclude = Exclude cases with user-missing values
dialog-ratio-missing-include = Treat user-missing values as valid
dialog-ratio-dispersion = Dispersion
dialog-ratio-stat-aad = AAD
dialog-ratio-stat-cod = COD
dialog-ratio-stat-prd = Price-related differential (PRD)
dialog-ratio-stat-mdcov = Median-centered COV
dialog-ratio-stat-mncov = Mean-centered COV
dialog-ratio-stat-stddev = Std. deviation
dialog-ratio-stat-range = Range
dialog-ratio-stat-min = Minimum
dialog-ratio-stat-max = Maximum
dialog-ratio-concentration = Concentration Index
dialog-ratio-wcoc-label = Within % of median:
dialog-ratio-bcoc-label = Between proportions:
dialog-ratio-bcoc-title = Between Proportions
dialog-ratio-bcoc-min = Low proportion:
dialog-ratio-bcoc-max = High proportion:
dialog-ratio-bcoc-pairs = Pairs:
dialog-ratio-wcoc-title = Within Percent of Median
dialog-ratio-wcoc-pct = Percent of median:
dialog-ratio-wcoc-list = Percent:
ratio-outfile-sav-unsupported = Saving Ratio Statistics directly to .sav is not supported yet; use .csv, .stc, or a dataset name.

output-ratio-title = Ratio Statistics
output-ratio-table-title = Ratio Statistics Tables
output-ratio-case-summary = Case Processing Summary
output-ratio-stats-for = Ratio Statistics for
output-ratio-col-group = Group
output-ratio-col-total = Total
output-ratio-col-valid-n = Valid N
output-ratio-col-excluded-n = Excluded
output-ratio-col-total-n = Total N
output-ratio-col-pct = Percent
output-ratio-col-median = Median
output-ratio-col-med-ci-low = Median CI Lower
output-ratio-col-med-ci-high = Median CI Upper
output-ratio-col-med-cov = Actual Coverage (%)
output-ratio-col-mean = Mean
output-ratio-col-mean-ci-low = Mean CI Lower
output-ratio-col-mean-ci-high = Mean CI Upper
output-ratio-col-wgtmean = Weighted Mean
output-ratio-col-wmn-ci-low = Wgt Mean CI Lower
output-ratio-col-wmn-ci-high = Wgt Mean CI Upper
output-ratio-col-min = Minimum
output-ratio-col-max = Maximum
output-ratio-col-range = Range
output-ratio-col-stddev = Std. Deviation
output-ratio-col-aad = AAD
output-ratio-col-cod = COD
output-ratio-col-mdcov = Median COV
output-ratio-col-mncov = Mean COV
output-ratio-col-prd = PRD
output-ratio-col-wcoc = Within
output-ratio-col-bcoc = Between
