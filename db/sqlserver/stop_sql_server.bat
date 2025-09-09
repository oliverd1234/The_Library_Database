@echo off
docker-compose -f docker-compose.yml down -v
docker system prune -af --volumes
pause