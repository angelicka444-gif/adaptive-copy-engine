# Журнал работ

Журнал содержит фактические события по времени. Не удалять неудачные попытки и не переписывать историю так, будто работа шла иначе.

## 2026-12-06 — Инициализация публичного репозитория

- Владелец создал публичный репозиторий `angelicka444-gif/adaptive-copy-engine`.
- Проверено через GitHub API: репозиторий существует, visibility = public, default branch = main, до инициализации размер = 0.
- Создан первый коммит с `README.md`: `be7c97020e227bb27164e631a445c948fbf22f9f`.
- Подготовлена начальная структура переносимой документации проекта.
- В доступной библиотеке и подключённых репозиториях на момент настройки не найдены материалы, которые можно достоверно идентифицировать как исходники ACE. Найденные рядом C++-исходники относятся к отдельному проекту PW Tool и не должны ошибочно импортироваться в ACE.
- Статус реализации оставлен неизвестным; не сделано предположений о языке, архитектуре или алгоритме.


## 2026-12-06 — Зафиксировано правило критической эскалации

- Владелец распорядился не беспокоить его по ACE, кроме супер-критических вопросов.
- Правило внесено в `AGENTS.md`, `AI_CONTEXT.md`, `PROJECT_MEMORY.md`, `DECISIONS.md` и `CURRENT_STATE.md`.
- Зафиксировано: обычные решения принимать автономно; некритические блокировки изолировать и обходить; рутинные статусы/уточнения/напоминания не отправлять; обращаться только при существенном риске данных/безопасности, необратимом действии без разрешения, серьёзном юридическом риске или неустранимой критической блокировке, требующей действия владельца.


- Правило критической эскалации добавлено также в инструкции двух действующих автоматизаций ACE: «Adaptive Engine — разработка» и «Adaptive Engine — QA».
- Отдельную одноразовую задачу ровно через 6 часов создать не удалось: текущий лимит расписаний исчерпан (3 из 3 активных). Само правило уже записано и применяется немедленно; отдельное отложенное дублирование не является условием его действия.


## 2026-12-06 — Импорт восстановленного прототипа ACE в постоянный репозиторий

- Найден принадлежащий владельцу репозиторий angelicka444-gif/adaptive-copy-engine; прочитаны обязательные AGENTS.md, AI_CONTEXT.md, PROJECT_MEMORY.md, BACKUP_AND_RECOVERY.md и актуальные журналы.
- Восстановлен архив AdaptiveCopyEngine-prototype-2026-12-06.zip; проверено содержимое архива, извлечены CMake, C++ исходники, тесты и инженерные документы.
- Независимая проверка восстановленного архива: Linux, GCC 14.2.0, CMake Release; configure/build успешны, CTest 1/1, прямой запуск 15/15 assertions. После ручного переноса исходников через GitHub API точный удалённый snapshot не пересобирался; это явно отмечено в TESTING.md.
- Импортированы исходники и документация; build outputs и временные артефакты не добавлялись.
- Выявлено расхождение лицензирования: восстановленный пакет содержал MIT LICENSE и утверждение о MIT, но постоянная память владельца фиксирует, что лицензия проекта не выбрана. Во избежание самовольного юридического решения LICENSE не импортировался; статус и licensing audit приведены к факту.
- Не выполнялись Windows-сборка, shell QA, физические испытания устройств и бенчмарки.
- Ранее названные локальные Git SHA не подтверждены доступной .git историей восстановленного каталога; не приписываются GitHub.


## 2026-12-06 — Verify repository baseline and enforce strict buffer cap

- Located the dedicated public repository `angelicka444-gif/adaptive-copy-engine` and read its mandatory `AGENTS.md`, `AI_CONTEXT.md`, `PROJECT_MEMORY.md`, `BACKUP_AND_RECOVERY.md`, requirements, decisions, roadmap and test records.
- Verified that the repository already contained the earlier imported C++17 planner, CMake project and 15 deterministic tests; this corrected the previous session's mistaken assumption that no ACE repository/source was available.
- Recovered the fuller working snapshot from `AdaptiveCopyEngine-prototype-2026-12-06.zip`, compared its planner scope with the repository and used the repository's existing code as the source of truth.
- Found a remaining hard-cap edge case: if `min_buffer_per_io_bytes` exceeded `max_buffer_budget_bytes`, the old `max(min, max)` expression raised the effective hard cap. Fixed the budget calculation and invalid-input fallback so the configured maximum wins.
- Added a regression test for minimum > maximum. GCC 14.2.0 Release, Clang 17 Release, and GCC Debug ASan+UBSan each passed CMake build, CTest 1/1 and all 16 assertions on Linux x86_64.
- No Windows build, real copy, Shell integration, hardware benchmark or release was performed. No `LICENSE` file was added because the repository's owner-approved decision says the project licence remains unselected; the MIT file in the temporary archive was intentionally excluded.


## 2026-12-07 — Workload scanner increment

- Rechecked repository main and restored project context from mandatory files and actual source.
- Added include/adaptive_copy/scanner.hpp, src/scanner.cpp, tests/scanner_tests.cpp; integrated ace_scanner library and workload_scanner CTest target in root CMakeLists.txt.
- Implemented recursive/nonrecursive regular-file scan, byte and count aggregation, inclusive thresholds, invalid-threshold rejection, issue reporting, overflow-safe accumulation and symlink avoidance.
- Added Windows-specific GetFileAttributesW / FILE_ATTRIBUTE_REPARSE_POINT handling to skip junctions and reparse points. Source has not been compiled on Windows.
- Local standalone scanner harness passed GCC 14.2 Release, Clang 17 Release and GCC Debug ASan+UBSan; CTest 1/1 and 12 assertions in each. Final harness builds had no compiler warnings; Linux symlink-cycle test executed and passed.
- Root repository combined CMake build, Windows/MSVC build, ACL-denied and disappearing-file deterministic tests were not run.
- No license, binary, release tag or product release was created.


- Final status refresh: CURRENT_STATE.md was committed as fa7b2d096efe51197cd636bb091532c58034c543; the parent HEAD was 76af5938a9de6e1498f45b42cf2bc70c1d224ebe. Scanner increment source, CMake integration, tests, architecture, changelog, roadmap, memory and testing notes are now present on main. The last WORK_LOG update is the final documentation commit for this run; its resulting SHA is available in GitHub commit history.


- State-document correction committed: 7bd1400a12974714986c9cdff071c50960291a65. This is a documentation-only correction to the scanner increment; implementation source and tests are unchanged.
- GitHub Actions Repository integrity run 47749222543 completed successfully for commit 5ef3c8e4a9d3dbaa855e7b56fb73beeeb5cec702. The final state-only commits are not yet associated with a completed workflow result at the time of this log update.


- Added docs/BUILD_REPORT_2026-12-07.md in commit 4d37a2dd1ed6bed3d790f5b5500ada992eea91e2 and linked it from CURRENT_STATE.md. The report distinguishes standalone scanner-harness verification from the not-yet-run full repository build and lists all untested Windows and race/error cases.
- CURRENT_STATE.md update commit: b104c44a6fd6aed382850e6188d84a6baa1c7efd. No release tag or binary was created.


- Final branch-state snapshot recorded main HEAD 4d09e8214aaab8fad97fe11c39bbb93c7a459e62; CURRENT_STATE.md refresh was committed as 897e383497995859a4ff8c951d11c54d7072164d. This final handoff log is committed separately and follows that state snapshot without rewriting history.


## 2026-12-07 — Independent QA audit
- Verified remote main HEAD before audit: b2e5c5f85703c0cd9903f19c3d62ef1faaf7ada8.
- Reviewed scanner header/source/tests, top-level CMake and previous build report. Found missing deterministic iterator/access/race tests and that prior scanner builds used a standalone harness rather than the complete root project.
- Opened https://github.com/angelicka444-gif/adaptive-copy-engine/issues/1 with reproducible acceptance criteria.
- Tried cloning exact repository to /tmp/ace-qa; network DNS resolution for github.com failed. Consequently no root build/CTest was run in this audit.
- Verified GitHub Actions Repository integrity run 47749369408 completed successfully; this is not compilation evidence.
- Checked Microsoft Windows Release Health: Windows 11 26H2 GA build 26300.10075 / KB5132057 is the current baseline. No Windows host was available for ACE testing.
- Added docs/QA_HANDOFF_2026-12-07.md; corrected PROJECT_STATUS.md, TEST_PLAN.md, TESTING.md and CHANGELOG.md. No source code or licence changes, no release artifact.
