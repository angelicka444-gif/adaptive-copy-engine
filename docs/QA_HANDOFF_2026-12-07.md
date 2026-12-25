# QA handoff — 2026-12-07

Этот документ — историческая запись раннего этапа C++ scanner. Он не описывает текущую реализацию ACE.

## Исторический контекст
На момент исходной проверки scanner, CopyJob, GUI и Explorer integration ещё не были реализованы. Проверки проводились отдельно от современного Rust desktop-продукта. Не переносить старые результаты на текущий HEAD.

## Текущая QA-политика
- Stable Rust/Cargo.
- Portable Windows x64 GUI и CLI.
- Проверки CopyJob safety, cancellation, bounded memory, Unicode/long paths, symlink/reparse и source mutation.
- Explorer context actions и file-drop clipboard проверяются на hosted Windows runner и, отдельно, на реальных Windows 10/11 системах.
- Распространение ACE исключительно portable; никаких системных установочных компонентов.
- Hosted CI не является доказательством runtime-поддержки конкретной Windows версии.

## Release gate
Официальный выпуск включает GUI EXE, CLI EXE, portable ZIP, QA report и SHA-256. Каждый asset должен быть привязан к одному exact commit/version и доступен для скачивания.
