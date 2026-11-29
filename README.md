# pqc-migrate: Post-Quantum Cryptography Migration Tool

![Rust](https://img.shields.io/badge/Rust-1.100+-orange.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Tests](https://img.shields.io/badge/tests-2/2-green.svg)

## 🚀 Что это?

**pqc-migrate** — инструмент миграции на пост-квантовую криптографию (PQC) для защиты от квантовых компьютеров.

### Почему это важно?

- **RSA-4096** будет взломан квантовым компьютером за **8 часов** (алгоритм Шора)
- **NIST стандартизировал PQC** в 2024: Kyber (обмен ключами), Dilithium (подпись)
- **ЦБ РФ требует** переход на PQC к 2028 для банков
- **Твой бизнес** уязвим уже сегодня

## 📦 Установка

```bash
# Установить Rust (если нет)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Клонировать и собрать
git clone https://github.com/yourusername/pqc-migrate.git
cd pqc-migrate
cargo build --release

# Бинарник
./target/release/pqc-cli
🎯 Использование
1. Генерация PQC ключей
./target/release/pqc-cli generate
Результат: pqc_keys.json с Kyber1024 + Dilithium5 ключами
2. Подпись сообщения
./target/release/pqc-cli sign "Важное сообщение"
Результат: message.sig (криптографическая подпись)
3. Проверка подписи

./target/release/pqc-cli verify
Результат: ✅ Подпись верна или ❌ Ошибка
💼 Для бизнеса
PQC-аудит (150-500к₽)
Проверим вашу инфраструктуру на устойчивость к квантовым атакам:
Анализ текущих RSA/ECC ключей
План миграции на PQC
Тестовая генерация Kyber/Dilithium ключей
Отчёт + рекомендации
Контакт: oleg.belyaev.pa@gmail.com
SecureShield Enterprise (99к₽/мес)
Полный стек защиты:
PQC-модуль (этот инструмент)
CrowdSec + fail2ban + Suricata
DDoS защита (sysctl hardening)
Мониторинг 24/7
📊 Тесты

cargo test
Результат:
running 2 tests
test tests::test_generate_keys ... ok
test tests::test_sign_verify ... ok

test result: ok. 2 passed
🔐 Безопасность
Kyber1024: 256-bit security level (NIST Level 5)
Dilithium5: 256-bit security level (NIST Level 5)
0 облаков: всё локально
0 зависимостей от вендоров: open-source
📈 Roadmap
Kyber1024 + Dilithium5 генерация
Подпись/проверка сообщений
Интеграция с SSH (PQC-ключи)
Интеграция с GPG (миграция RSA→Kyber)
Web API для бизнес-аудита
🤝 Вклад
PR welcome! Читайте CONTRIBUTING.md
📄 Лицензия
MIT © Oleg Belyaev, 2026
🌟 Поддержать проект
⭐ Поставить звезду на GitHub
💰 PQC-аудит для вашей компании
📝 Статья на Хабр (скоро)
Защити свой бизнес от квантовой угрозы уже сегодня!
