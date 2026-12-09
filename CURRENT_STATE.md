# Текущее состояние проекта

**Последняя актуализация:** 2026-12-09  
**Версия продукта:** не установлена; релиза нет  
**Репозиторий:** https://github.com/angelicka444-gif/adaptive-copy-engine  
**Ветка:** main  
**Статус:** C++17 реализация существует как временный legacy reference; обязательный переход на чистый Rust утверждён 2026-12-09. Rust-порт ещё не начат/не подтверждён; продукт не готов к Windows-релизу.

## Реализовано
- StrategyPlanner и Workload Scanner с ограничением retained diagnostics (default cap 1024) и счётчиком отброшенных записей; CLI использует zero-retention для advisory pre-scan.
- Root CMake: библиотеки planner/scanner/copy, CLI и четыре CTest target.
- CopyOneFile: bounded buffer до 8 MiB; эксклюзивный sibling temp; flush + _commit/fsync; повторная проверка размера/mtime источника; публикация hard link без замены существующего target; отмена удаляет только активный temp.
- CopyDirectoryTree: рекурсивное копирование дерева, создание пустых каталогов, merge в существующую папку, no-overwrite, per-file callback outcomes и streaming issue callback; отмена оставляет опубликованные файлы и останавливает обход; ограничение глубины; отказ от symlink/reparse point во всех существующих компонентах source path и destination parent, запрет destination внутри source.
- Необычные элементы дерева (symlink/reparse point, не-regular entry) не копируются как обычные файлы. Windows directory reparse points отмечаются issue. Проверка компонентов пути до canonicalization закрывает очевидные symlink-ancestor обходы (race между проверкой и использованием всё ещё требует handle-based защиты).
- ace_cli copy <source-file-or-directory> <destination>: StrategyPlanner задаёт ограниченный размер буфера; CLI печатает результаты/сводку и возвращает коды 0 success, 1 failure/incomplete, 2 conflict, 3 cancellation, 64 usage.

## Проверки и доказательства
- Текущий HEAD: 9606fecc829c44f9855799880cd30e8822767d69; bounded scanner diagnostics и zero-retention CLI pre-scan прошли полный CI.
- GitHub Actions run 48001889217: GCC 15.2, Clang 21.1 и MSVC 19.52; root configure/build и 4/4 CTest прошли на всех трёх job после bounded diagnostics. Repository integrity run 48001889244 прошёл.
- Symlink tests: runs 48001157241 и 48001315219 прошли на GCC/Clang/MSVC, все 4 CTest; repository integrity также PASS.
- Предыдущий run 47991550144 был красным на Windows из-за несовпадения ожидания symlink test; исправлены Windows detection и корректная per-file skipped outcome. Не скрывать этот отрицательный запуск.
- Дополнительный CI run 48000999734 выявил compile error в новом тестовом коде: блок directory/root symlink был вставлен до объявления тестовых fixtures. Исправление перенесло блок в конец сценария; повторная проверка ожидается.
- MSVC CI подтверждает компиляцию/тесты на hosted Windows runner, но не реальный runtime QA на Windows 11 и Windows 10 22H2 у пользователей.

## Известные ограничения / не доказано
- Hard-link publication может быть недоступна на некоторых файловых системах или политиках; ACE fail-closed, без небезопасного rename fallback.
- Нет гарантии защиты от всех TOCTOU/source mutation races: size/mtime recheck не является snapshot источника.
- Не подтверждены long paths, Unicode edge cases на Windows, ACL/share-lock/disk-full runtime, Windows reparse-point matrix на реальных ОС, concurrent tree mutation.
- Нет hash verification, сохранения всех метаданных/ACL/ADS, pause/resume, GUI, Explorer integration, installer, физического benchmark.
- Scanner deterministic entry-status/disappearance injection и Windows ACL runtime QA остаются открытыми в issue #1.

## Следующие шаги
1. Устранить pathname TOCTOU в CopyJob посредством handle-based открытия/публикации и добавить fault-injection seam для read/write/disk-full/cancel.
2. Устранить выявленные race/security gaps, добавить детерминированные fault-injection тесты.
3. Реализовать целостность (hash/verify), метаданные и реальную Windows runtime QA.
4. GUI, затем документированная Explorer Shell integration, installer и релизные критерии.

## Ограничения проекта
- Не заявлять Windows support до реальных runtime tests на Windows 11 latest GA и Windows 10 22H2 x64 с фиксацией edition/build/KB/ESU.
- Не заявлять преимущество скорости без воспроизводимых физических benchmarks.
- Лицензия не выбрана; LICENSE не добавлять.
- Не копировать код FastCopy.


## Checkpoint 2026-12-09
- Проверен branch `main`: HEAD `69ab72df75c95e75177aa4a2c91fbcba25e752a0`; родитель `7c28aaa9712762727c366adfdd3bed9eb36efcdb`. Рабочее дерево недоступно как локальный checkout в этой среде.
- Issues #1 и #2 открыты. #2 остаётся главным треком; #1 не блокирует независимые изменения.
- Последний push workflow, доступный для этого HEAD: только Repository integrity run `48003075070` (success). C++ matrix run для этого HEAD в push-событиях не найден; ранее подтверждённые matrix результаты относятся к другим SHA и не переносятся автоматически на текущий HEAD.
- `git clone --depth 1 https://github.com/angelicka444-gif/adaptive-copy-engine.git /tmp/ace-work` в этой среде завершился ошибкой DNS `Could not resolve host: github.com`; поэтому clean build/CTest текущего точного HEAD здесь не запускались.
- Source review подтвердил незакрытый TOCTOU: проверка компонентов пути и последующие `ifstream`/filesystem path операции не привязаны к одному открытому handle. Size/mtime recheck не является snapshot-гарантией. Не выдавать это за исправленное.
- Следующий безопасный шаг: локальный доступный checkout/CI на новом code commit, затем handle-based file open (Windows и POSIX отдельно), deterministic fault injection и полный C++ matrix.


## Архитектурное решение 2026-12-09: Rust-only

Владелец утвердил переход на чистый Rust без C++ и других языков реализации. Текущие C++ файлы, CMake и CTest — временный reference для восстановления поведения и тестовых требований, а не целевая архитектура. До завершения миграции не добавлять новые возможности в C++.

Следующий этап — инвентаризация контрактов и тестов, затем Cargo foundation и перенос StrategyPlanner/Scanner/CopyJob/CLI. Главный известный security gap — pathname TOCTOU; Rust реализация должна закрыть его через handle-/descriptor-based операции, а не механически воспроизводить текущие path-based вызовы.

Переходная стадия не считается Rust implementation. C++ CI оставить только как временный legacy baseline до подтверждения Rust parity; затем удалить весь C++/CMake/CTest стек и non-Rust executable project tooling. Конфигурационные TOML/YAML и Markdown документация остаются форматами проекта, а не языками реализации.
