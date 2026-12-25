# Политика portable release pipeline

## Цель
Единственный формат поставки ACE — portable Windows x64.

## Обязательный порядок
1. Checkout, stable Rust/MSVC toolchain и Cargo cache.
2. Прочитать SemVer из Cargo.toml и проверить тег.
3. Собрать GUI и CLI для x86_64-pc-windows-msvc.
4. Немедленно загрузить QA-pending GUI/CLI EXE artifact с BUILD-STATUS.txt.
5. Независимо выполнить fmt, Clippy -D warnings и cargo test.
6. Выполнить PE audit, Explorer smoke и screenshot реального запущенного GUI.
7. Только после успешных обязательных gates создать portable ZIP, RELEASE-QA.txt и SHA256SUMS.txt.
8. Опубликовать GUI EXE, CLI EXE, portable ZIP, QA report и checksums в GitHub Release.

## Статус и достоверность
- QA-pending artifact не является проверенным релизом.
- Continue-on-error на независимых QA steps должен завершаться итоговым fail gate при любом обязательном провале.
- Успешная компиляция не означает успешный GUI launch, screenshot или release upload.
- Hosted runner не доказывает совместимость физических Windows 10/11.
- Каждый отчет привязывается к exact SHA, run URL и UTC timestamp.

## README freshness
При изменении продукта или CI обновлять README в том же commit. Автоматический README release workflow отражает только реально опубликованные Release assets.
