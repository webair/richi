# Richi Remote Lock

Hokuspokus simsalabich, Schloss vom richi, öffne dich!

## Initialization
Load the variables from `.env` automatically with [direnv](https://direnv.net):
```sh
direnv allow
```

## Run Local Environment
```sh
docker compose up -d --build
```

The app runs on http://localhost:8080.

`docker-compose.override.yml` adds local-only services, such as a simulated Nuki lock that logs received lock actions:
```sh
docker compose logs -f nuki-simulator
```

## Set Up Production Environment
```sh
./scripts/setup-production.sh <user>@<host> <deploy-dir>
```

## Deploy to Production Environment
Push to `main`, see `.github/workflows`.

## MQTT Proxy on Raspberry Pi
The Nuki lock only speaks plain MQTT, so the Pi forwards it as MQTT over WebSockets through Caddy:
```sh
websocat --binary --protocol mqtt tcp-l:0.0.0.0:1883 wss://<host>/mqtt
```
