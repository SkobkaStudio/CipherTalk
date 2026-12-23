# Внешний доступ и туннели

## Главное про 200 Мбит/с

Ни один бесплатный сервис не даёт **гарантированных** 200 Мбит/с: скорость
ограничена вашим исходящим каналом, CPU сервера, маршрутом до узла туннеля и
чужими серверами. Ниже два бесплатных варианта с разными компромиссами.

## 1. Tailscale — самый быстрый для личного доступа (рекомендуется)

Tailscale строит WireGuard-сеть между устройствами. При доступном NAT
соединение идёт **напрямую** между вашим ПК/телефоном и сервером, без
посредника, поэтому скорость близка к линейной скорости вашего тарифа.
DERP-релеи включаются только при невозможности прямого соединения.

```bash
# на armbian
sudo /opt/ciphertalk/scripts/install-tailscale.sh
sudo tailscale up
tailscale ip -4
```

Затем установите Tailscale на телефон/ПК и войдите в тот же аккаунт. Откройте
`http://<tailscale-ip>:8081` (приложение слушает только localhost, поэтому для
публичного HTTPS проще `tailscale serve`):

```bash
# после включения MagicDNS/HTTPS в консоли Tailscale
sudo tailscale serve --bg --https=443 http://127.0.0.1:8081
tailscale serve status
```

`https://server2.<tailnet>.ts.net` получит сертификат Let's Encrypt и будет
работать с камерой/микрофоном/уведомлениями. Это не обязательно 200 Мбит/с:
итог зависит от маршрута и нагрузки, но это лучший бесплатный вариант для
скорости. Для максимальной скорости проверьте `tailscale ping` — он показывает
`direct` или `via DERP`.

## 2. Cloudflare Tunnel — без аккаунта, но URL временный

Cloudflare бесплатно не ограничивает throughput явно, но не гарантирует
скорость и запрещает использовать бесплатный Tunnel для больших медиа-раздач.
Он удобен, когда не хочется ставить клиент на телефон.

```bash
sudo /opt/ciphertalk/scripts/install-cloudflared.sh
sudo /opt/ciphertalk/scripts/start-cloudflared.sh
# в другом терминале — текущий URL:
/opt/ciphertalk/scripts/tunnel-url.sh
```

На сервере также установлен `ciphertalk-cloudflared.service`, поэтому быстрый
туннель уже запущен. URL меняется при каждом перезапуске; всегда смотрите его
через `/opt/ciphertalk/scripts/tunnel-url.sh`. HTTPS-сертификат Cloudflare валиден, но перед использованием
убедитесь, что вам подходит передача трафика через Cloudflare.

Для постоянного домена нужен аккаунт Cloudflare и named tunnel:

```bash
cloudflared tunnel login
cloudflared tunnel create ciphertalk
cloudflared tunnel route dns ciphertalk chat.example.com
cloudflared tunnel run --token "$CLOUDFLARE_TUNNEL_TOKEN"
```

Опциональный systemd-юнит для быстрого туннеля лежит в
`deploy/ciphertalk-cloudflared.service`; его не рекомендуется включать без
понимания того, что URL изменится после перезапуска.

## WebRTC и звонки

Туннель проксирует только HTTP/WebSocket. Голос/видео по-прежнему идут
напрямую через WebRTC или через TURN. На сервере настроен OpenRelay TURN
(общий бесплатный, 20 ГБ/мес, не гарантирует стабильность). Для частых
междугородних звонков лучше поднять свой coturn или использовать Tailscale.

## Что не стоит делать

* Не публикуйте порт 5432 (PostgreSQL) и 6379 (Redis) наружу.
* Не используйте ngrok free для 200 Мбит/с: у него ограничения и меньше
  контроля.
* Не рассчитывайте на 200 Мбит/с через бесплатный разделяемый TURN/Cloudflare;
  это медиа-сервисы для голоса, а не файловый CDN.
