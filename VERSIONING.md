# Версионирование ACE

**Единый источник версии:** поле `[package].version` в корневом `Cargo.toml`.

Ни NSIS, ни workflow, ни README не задают версию продукта независимо. GitHub Actions читает SemVer из Cargo.toml и передаёт его в установщик, PE metadata, portable ZIP, контрольные суммы, временную ветку и GitHub Release.

## Схема

ACE использует Semantic Versioning `MAJOR.MINOR.PATCH`:

- **PATCH** — исправления ошибок, безопасности, совместимости и упаковки без изменения публичного поведения.
- **MINOR** — новые обратно совместимые пользовательские функции.
- **MAJOR** — несовместимые изменения форматов, поведения или публичных интерфейсов.

Для каждого опубликованного релиза создаётся неизменяемый тег `vX.Y.Z`. Версия в теге обязана совпадать с Cargo.toml. Повторно использовать номер уже опубликованного релиза нельзя.

## Текущая версия

- Текущая версия исходников: **1.0.1**.
- Это первый патч-релиз после 1.0.0, но пока release candidate до прохождения CI.
- Предыдущие файлы с именами `ACE-Setup-1.0.0.exe` и `ACE-Portable-1.0.0-win-x64.zip` были временной публикацией старого snapshot, не полноценным GitHub Release и не содержат исправлений от 24 декабря.
- Следующий исправительный выпуск после 1.0.1 будет 1.0.2; новая обратно совместимая функция — 1.1.0.

## Где применяется версия

| Компонент | Источник |
|---|---|
| Rust CLI `ace --version` | `env!("CARGO_PKG_VERSION")` |
| GUI title | `env!("CARGO_PKG_VERSION")` |
| PE FileVersion/ProductVersion | `CARGO_PKG_VERSION` из build.rs |
| Setup EXE filename и NSIS metadata | output version шага workflow из Cargo.toml |
| Portable ZIP filename и `ACE-VERSION.txt` | тот же output workflow |
| Git tag и GitHub Release | `v` + тот же output workflow |
| Temporary release branch | `release/vX.Y.Z/` |

CI завершает работу ошибкой, если tag не соответствует версии Cargo.toml или один из бинарников/установщик не отражает её.
