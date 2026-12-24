# Обязательные исправления GUI и Windows Explorer — 24 декабря 2026

**Владелец:** подтверждённые обязательные требования.  
**Приоритет:** блокируют выпуск. Ни один из пяти пунктов нельзя считать закрытым только по факту компиляции.  
**Порядок:** документация → пункт 1 → проверка и отдельный отчёт/пакет → пункт 2 → ... → пункт 5. Не останавливать работу для ожидания ответа владельца.

## Область изменений

Все исправления выполняются в продуктовой реализации на stable Rust и штатных Windows API. Не добавлять C++ runtime, внедрение в Explorer, глобальные клавиатурные хуки или тяжёлые сторонние оболочки. CLI должен сохранить нормальное консольное поведение; скрытый режим относится только к GUI.

## Пункт 1. Иконка в EXE и Проводнике

**REQ-017 — обязательное.** Итоговый GUI EXE обязан содержать собственный Windows icon resource (группу иконок с подходящими размерами/глубиной цвета), чтобы значок отображался непосредственно у файла в Проводнике: в списках файлов, подробностях и свойствах. Иконка ярлыка Пуска сама по себе не удовлетворяет требование.

Критерии приёмки:
- Ресурс иконки встроен в конечный `ace-gui.exe`, а не только в ярлык/установщик.
- Проводник получает иконку из EXE после установки и для portable-копии.
- Windows PE/resource inspection подтверждает наличие ресурса; сборка CI проверяет его.
- Имя/путь иконки не зависят от текущего рабочего каталога.

## Пункт 2. GUI без консольного окна

**REQ-018 — обязательное.** Обычный запуск `ace-gui.exe` не должен создавать или показывать консольное окно и не должен оставлять консольный процесс/окно в фоне. GUI собирается для Windows subsystem (GUI). CLI `ace.exe` остаётся console subsystem.

Критерии приёмки:
- Проверка PE subsystem для GUI подтверждает WINDOWS/GUI, для CLI — CONSOLE.
- Запуск GUI из Пуска, Проводника, ярлыка и родительского процесса не вызывает мигания или появления консоли.
- GUI сохраняет stdout/stderr-диагностику в файл/механизм логирования только там, где это предусмотрено; консоль не используется как скрытая зависимость.
- Smoke test запускает GUI и проверяет отсутствие прикреплённой/созданной консоли; CLI-команды продолжают работать.

## Пункт 3. Объяснимый алгоритм и решение StrategyPlanner

**REQ-019 — обязательное.** Во время подготовки и выполнения копирования GUI показывает выбранную стратегию/алгоритм и объясняет, почему он выбран и на каких входных данных основано решение.

Критерии приёмки:
- До и во время копирования видны название стратегии, выбранные параметры и короткое понятное объяснение.
- Отображаются только реально использованные входы: размер/число файлов, сведения о памяти и дисках, доступность сведений о носителях, ограничения и безопасные значения по умолчанию.
- Для неизвестной топологии/недоступных измерений прямо написано, что данные неизвестны и применён консервативный fallback; предположения не выдаются за измерения.
- Решение GUI берёт из результата того же планировщика, который используется исполнителем, а не рассчитывает отдельную декоративную строку.
- Тесты связывают фактический план исполнителя, отображаемую стратегию и объяснение.

## Пункт 4. Прозрачная многопоточность

**REQ-020 — обязательное.** GUI показывает фактическую многопоточность текущей операции копирования, а не просто наличие настройки или плановое число потоков.

Критерии приёмки:
- Видно фактическое число активных/выделенных worker threads, состояние очереди и реально применённый размер буфера/лимит памяти, насколько эти данные предоставляет executor.
- Различаются запланированное и фактическое число потоков; если ограничение, малый объём или безопасность свели параллельность к одному потоку, GUI объясняет причину.
- Данные поступают от executor/планировщика. UI не подменяет фактические значения расчётными или фиксированными цифрами.
- Тесты подтверждают, что несколько независимых файлов действительно обрабатываются пулом потоков, а UI-сводка соответствует состоянию executor.
- Нельзя обещать ускорение без воспроизводимых сравнительных измерений.

## Пункт 5. Управление интеграцией контекстного меню Explorer из GUI

**REQ-021 — обязательное.** В настройках GUI пользователь может установить и удалить per-user интеграцию ACE в контекстное меню Windows Explorer без переустановки программы.

Критерии приёмки:
- GUI показывает фактический статус интеграции (установлена/не установлена/частично или некорректно зарегистрирована).
- Есть явные действия «Добавить интеграцию» и «Удалить интеграцию», с подтверждением результата и сообщением об ошибке.
- Установка/удаление затрагивает только принадлежащие ACE ключи в HKCU, не требует административных прав, не перезаписывает чужие регистрации и не затрагивает пользовательские данные.
- Команды для файлов/папок и фона папки используют безопасное quoting и существующие entry points ACE.
- Повторная установка/удаление идемпотентны; uninstall приложения также удаляет регистрацию.
- Тесты проверяют добавление, повторное добавление, удаление, повторное удаление, частичное состояние и безопасный uninstall.

## Правило отчёта и публикации по каждому пункту

После каждого пункта отдельным сообщением фиксировать:
1. Что было изменено и какие файлы/компоненты затронуты.
2. Коммит и точный SHA.
3. Проверки, реально завершившиеся PASS, и среда проверки.
4. Что не удалось проверить на реальном Windows 10/11 устройстве (не выдавать hosted CI за runtime-проверку).
5. Ссылки на опубликованные установщик/portable пакет и контрольные суммы; отдельно указывать, является ли это полноценным GitHub Release или временной публикацией через ветку.

После отчёта сразу переходить к следующему пункту. Порядок фиксирован: REQ-017 → REQ-018 → REQ-019 → REQ-020 → REQ-021. Публиковать отдельный проверенный инкремент для каждого пункта; не включать незаконченные последующие пункты в отчёт как реализованные.

## Текущий статус после внесения изменений — 2026-12-24

Все пять требований внесены в исходный код ветки `work/v1.0-copy-core`, но по прямому распоряжению владельца не запускались сборки, тесты и runtime-проверки. Поэтому их статус — **«реализовано в коде, не проверено»**, не «проверено/готово».

| ID | Код | Текущий статус |
|---|---|---|
| REQ-017 | ICO + PE icon resource + иконка NSIS Setup | Внесено, не проверено |
| REQ-018 | GUI subsystem только для ace-gui | Внесено, не проверено |
| REQ-019 | Фактический CopyPlan и объяснение в UI | Внесено, не проверено |
| REQ-020 | Живые счётчики активных/ожидающих worker threads | Внесено, не проверено |
| REQ-021 | Добавить/удалить Explorer integration из настроек GUI | Внесено, не проверено |

Ни один из этих пунктов не подтверждён работой на реальной Windows 10/11. Старый установщик и portable ZIP предшествуют изменениям и не должны распространяться как содержащие их.

Коммиты и фактический статус публикации см. в [WORK_LOG.md](WORK_LOG.md).


## Публикация бинарников

Workflow настроен на сборку и временную публикацию без проверок по указанию владельца. До подтверждения завершения workflow и обновления файлов в `temporary-release-files` бинарная публикация имеет статус **ожидается**. Пакет, если workflow завершится успешно, будет непроверенным. Полноценный GitHub Release/tag не создан.


## QA / version status update — 2026-12-24

Единый источник версии продукта — Cargo.toml = `1.0.1`; правила описаны в [VERSIONING.md](VERSIONING.md). Полная Windows QA workflow восстановлена: fmt, Clippy, tests, PE icon/subsystem/version audit, GUI launch, NSIS install/uninstall, Explorer registry lifecycle, Shell COM verbs, CF_HDROP file-backed probes and CLI cancellation.

REQ-017…REQ-021 остаются в статусе **QA pending** до окончания Actions на точном HEAD и появления актуальных installer/portable assets. Старые бинарники 1.0.0 не содержат исправлений от 24 декабря и не должны считаться результатом текущей работы.


## 2026-12-24 — Installer smoke follow-up

Windows CI reached the post-install GUI Explorer lifecycle self-test but failed to observe the ACE ownership marker on the wildcard shell key. The NSIS script used doubled registry path separators while the GUI uses canonical single separators. Installer and uninstaller registry paths have been normalized to single backslashes. REQ-021 remains QA pending until the rerun completes successfully; no Windows 10/11 device validation is claimed.


## 2026-12-24 — Windows smoke test process lifetime

The installer smoke test previously used PowerShell `Start-Process -Wait`, which can wait for the full child process tree. Since NSIS may launch the persistent ACE GUI from its finish-page option, this could block the smoke step indefinitely after a successful silent install. The workflow now waits on the installer/uninstaller process handles only, with a 60-second timeout and explicit cleanup of the launched GUI child. REQ-021 remains QA pending until the rerun completes.


## 2026-12-24 — Explorer Shell COM smoke isolation

Shell COM verb invocation now runs in a disposable background PowerShell job because the invoked command launches a persistent GUI. The workflow observes the real GUI process independently and terminates the helper after confirming launch. The smoke step has a bounded 10-minute timeout. REQ-021 remains QA pending until the full workflow and release publication complete.


## 2026-12-24 — Bound GUI probe execution

File-backed CF_HDROP probes now launch the GUI-subsystem executable through ProcessStartInfo and wait on the process handle with a 15-second bound, rather than relying on PowerShell's native command invocation semantics. The smoke log includes explicit stage markers. REQ-021 remains QA pending until the full workflow passes.


## 2026-12-24 — Direct Win32 registry query

The Windows smoke test showed the GUI did not detect the ACE ownership marker on the literal wildcard class key. Registry reads now use Win32 registry APIs rather than `reg.exe query`, preserving literal key semantics. This is a code correction only; REQ-021 remains QA pending until the next exact-main Windows run passes.


## 2026-12-24 — Formatting follow-up

The direct Win32 registry query change required rustfmt-only layout adjustments. No behavior changed in this follow-up. REQ-021 remains QA pending until the next complete Windows workflow passes.


## 2026-12-24 — Emergency EXE delivery path

Windows packaging now uploads GUI EXE, CLI EXE and NSIS Setup EXE with build SHA and checksums as a separate artifact immediately after Setup is created, before Explorer smoke. This prevents a later shell integration probe failure from discarding already-built executables. The artifact is explicitly not an official release. The UTF-16 registry decoder also uses `as_chunks::<2>()` to satisfy the active Windows Clippy toolchain.


## 2026-12-24 — Final installer QA harness correction

The latest Windows run passed all build checks, Explorer registration tests, Shell COM verbs, CF_HDROP probes and CLI cancellation. It then failed in the preservation test because PowerShell Registry provider `New-Item` does not accept `-LiteralPath`. Replaced with its supported `-Path` parameter. REQ-021 remains pending until the complete workflow—including uninstaller preservation, package uploads and GitHub Release—passes.


## 2026-12-24 — Uninstaller owner marker follow-up

The latest smoke run passed install, GUI integration lifecycle, Shell COM launch, CF_HDROP read/paste and CLI CTRL+BREAK cancellation. The final third-party-preservation test found the ACE.Owner marker still present after NSIS uninstall on the wildcard shell key. The uninstall section now repeats an explicit owner-value-only cleanup for all three reserved HKCU shell paths, conditional on exact marker data; third-party values and child keys remain intact. REQ-021 remains pending until the next exact-head workflow passes.
