#!/bin/bash
cd ~/AgriBridge
docker compose up -d
pkill -f agribridge-server 2>/dev/null
sleep 1
nohup cargo run -p agribridge-server > server.log 2>&1 &
sleep 6
curl -s http://127.0.0.1:3000/health
echo
