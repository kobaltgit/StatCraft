# IBM SPSS Statistics 27 — Локальная база спецификаций (Clean-Room)

Каталог содержит официальные англоязычные PDF-руководства **IBM SPSS Statistics 27** (источник: [IBM SPSS Statistics 27 Documentation](https://www.ibm.com/support/pages/ibm-spss-statistics-27-documentation)), используемые в Clean-Room расследованиях **Craft Anything** для верификации формул, синтаксиса `.sps` и структуры Output Viewer.

> **Примечание:** Файлы `*.pdf` исключены из git через `.gitignore`.

## Состав корпуса (`docs/spss27/`)

| Файл | Размер | Назначение в StatCraft | Целевые крейты / волны |
|---|---|---|---|
| `IBM_SPSS_Statistics_Algorithms.pdf` | 75.51 MB | Эталонные формулы, степени свободы, веса, tie-handling, критерии | `statcraft_algo` (Волны 1–4) |
| `IBM_SPSS_Statistics_Command_Syntax_Reference.pdf` | 13.11 MB | Грамматика `.sps`, подкоманды, ключевые слова, дефолты для `Paste` | `statcraft_syntax` (Волны 1–4) |
| `IBM_SPSS_Statistics_Core_System_User_Guide.pdf` | 1.40 MB | Базовый UI, диалоги, графики, правила вывода и экспорта | `statcraft_app`, `statcraft_reporting` |
| `IBM_SPSS_Statistics_Base.pdf` | 1.25 MB | Описательные статистики (`RATIO`, `PPLOT`), базовые тесты и таблицы | `statcraft_algo`, `statcraft_app` (Волна 1) |
| `GPL_Reference_Guide_for_IBM_SPSS_Statistics.pdf` | 3.08 MB | Спецификация графиков (Histogram, Boxplot, Scatter, Bar, Error Bars) | `statcraft_charts` [L3] (Волна 1) |
| `IBM_SPSS_Forecasting.pdf` | 0.53 MB | Временные ряды: ARIMA/SARIMA, экспоненциальное сглаживание, ACF/PACF | `statcraft_algo`, `statcraft_charts` (Волна 2) |
| `IBM_SPSS_Advanced_Statistics.pdf` | 0.80 MB | Линейные смешанные модели (`MIXED`), GLM/GZLM/GEE, Survival | `statcraft_algo` (Волна 3) |
| `IBM_SPSS_Decision_Trees.pdf` | 0.38 MB | Деревья решений: CHAID, Exhaustive CHAID, CRT, QUEST (`TREE`) | `statcraft_algo`, `statcraft_app` (Волна 4) |
| `IBM_SPSS_Complex_Samples.pdf` | 0.54 MB | Сложные выборки (`CSPLAN`, `CSDESCRIPTIVES`, `CSGLM`, `CSLOGISTIC`) | `statcraft_algo` (Волна 4) |
| `IBM_SPSS_Exact_Tests.pdf` | 1.85 MB | Точные и Монте-Карло критерии для малых/разреженных выборок | `statcraft_algo` (расширение Exact) |
