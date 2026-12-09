# StatCraft v0.4.12

[English](#english) | [Русский](#русский)

---

<a name="english"></a>
## English

StatCraft v0.4.12 introduces **Ratio Statistics (`RATIO STATISTICS` / `stat.ratio`)** with full **IBM SPSS Statistics 27** mathematical, syntax, and UI parity — completing the core descriptive statistics suite alongside `/OUTFILE` dataset/file export and polished `DialogKit` layout alignment.

### 📊 Ratio Statistics (`Analyze > Descriptive Statistics > Ratio...`)
* **L2 Mathematical Engine (`statcraft_algo::ratio`):**
  * Computes `Median`, `Mean`, `Weighted Mean`, `Min`, `Max`, `Range`, `SD`, `AAD`, `COD`, `MDCOV`, `MNCOV`, `PRD` (Price-Related Differential), and concentration indices (`WCOC`, `BCOC`).
  * Computes confidence intervals (`CIN`): Student-$t$ CI for Mean, nonparametric Binomial CI (with actual coverage %) for Median, and Delta-method CI for Weighted Mean.
  * Supports `BY` grouping (`ASCENDING` / `DESCENDING` / `NOSORT`) with `Total` summary row, `WEIGHT BY` integer frequency rounding, and `MISSING=EXCLUDE|INCLUDE`.
  * Golden Oracle verified against Python `scipy` ($\le 10^{-6}$, Block 24 in `docs/SPSS_ALGORITHMS_AUDIT.md`).
* **L5 Syntax & `/OUTFILE` Export (`statcraft_syntax`):**
  * Full bidirectional `.sps` round-trip for `RATIO STATISTICS num WITH denom [BY group ...] /MISSING=... /OUTFILE(...) /PRINT=...`.
  * `/OUTFILE` saves per-group and `Total` statistics directly into a new workspace dataset tab or exports to `.csv` / `.stc`.
* **L6 DialogKit UI & Output Viewer (`statcraft_app`):**
  * Canonical `RatioDialog` and `Statistics...` subdialog, Output Viewer pivot tables (`tables_ratio/`) with TSV/HTML/TXT export, and complete EN/RU Fluent localization.
  * Fixed `RatioDialog` column sizing and compact `24 px` variable slots with truncation and hover tooltips.

### 📋 Full Changelog for v0.4.12
```markdown
## [0.4.12] - 2026-12-09

### Added
- **Ratio Statistics (`RATIO STATISTICS`, `stat.ratio`, Spec 039):** L2 engine (`statcraft_algo::ratio`) with Median/Mean/Weighted Mean + CIN (Binomial/t/Delta), AAD, COD, MDCOV, MNCOV, PRD, WCOC/BCOC, BY grouping, WEIGHT BY integer rounding, /OUTFILE dataset/file export, L5 `RATIO STATISTICS` `.sps` round-trip, L6 `RatioDialog` + Output Viewer tables, Golden Oracle tests (Block 24).

### Fixed
- **`RatioDialog` Layout:** Fixed right sidebar `Statistics...` button width, compact `24 px` variable slots with tooltips, and vertical group sort controls.
```

---

<a name="русский"></a>
## Русский

Релиз StatCraft v0.4.12 добавляет процедуру **Статистики отношений (`RATIO STATISTICS` / `stat.ratio`)** с полным математическим, синтаксическим и интерфейсным паритетом **IBM SPSS Statistics 27**, включая экспорт результатов в новый датасет или файл (`/OUTFILE`) и доработанную верстку диалога `RatioDialog`.

### 📊 Статистики отношений (`Анализ → Описательные статистики → Отношения...`)
* **Математическое ядро L2 (`statcraft_algo::ratio`):**
  * Расчёт `Median`, `Mean`, `Weighted Mean`, `Min`, `Max`, `Range`, `SD`, `AAD`, `COD`, `MDCOV`, `MNCOV`, `PRD` (индекс регрессивности) и индексов концентрации (`WCOC`, `BCOC`).
  * Доверительные интервалы (`CIN`): $t$-ДИ для среднего, непараметрический биномиальный ДИ (с фактическим покрытием) для медианы и Delta-метод для взвешенного среднего.
  * Поддержка группировки `BY` (`ASCENDING` / `DESCENDING` / `NOSORT`) с итоговой строкой `Total`, округления частотных весов `WEIGHT BY` и режимов `MISSING=EXCLUDE|INCLUDE`.
  * Верификация Golden Oracle против Python `scipy` с точностью $\le 10^{-6}$ (Блок 24 в `docs/SPSS_ALGORITHMS_AUDIT_RU.md`).
* **Синтаксис L5 и экспорт `/OUTFILE` (`statcraft_syntax`):**
  * Полный двусторонний `.sps` round-trip для `RATIO STATISTICS num WITH denom [BY group ...] /MISSING=... /OUTFILE(...) /PRINT=...`.
  * Подкоманда `/OUTFILE` сохраняет статистики по группам и `Total` в новую вкладку датасета или во внешний файл (`.csv` / `.stc`).
* **Интерфейс `DialogKit` и `Output Viewer` (`statcraft_app`):**
  * Канонический диалог `RatioDialog` и поддиалог `Статистика...`, сводные таблицы в `Output Viewer` (`tables_ratio/`) с экспортом в TSV/HTML/TXT и полной локализацией EN/RU.
  * Исправлена верстка `RatioDialog`: фиксированные ширины колонок, ровная кнопка `Статистика...` (`90 × 24 px`) и компактные однострочные слоты переменных (`24 px`) с тултипами.

### 📋 Полный список изменений v0.4.12
```markdown
## [0.4.12] - 2026-12-09

### Added
- **Статистики отношений (`RATIO STATISTICS`, `stat.ratio`, Spec 039):** ядро L2 (`statcraft_algo::ratio`), ДИ (`CIN`), `AAD`, `COD`, `MDCOV`, `MNCOV`, `PRD`, `WCOC`/`BCOC`, группировка `BY`, округление весов `WEIGHT BY`, экспорт `/OUTFILE`, синтаксис `.sps`, диалог `RatioDialog`, таблицы Output Viewer и Golden Oracle (Блок 24).

### Fixed
- **Верстка `RatioDialog`:** исправлено сжатие кнопки `Статистика...`, выровнены компактные слоты переменных (`24 px`) с тултипами и вертикальный блок сортировки групп.
```
