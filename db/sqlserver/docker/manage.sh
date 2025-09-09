#!/bin/bash

case "$1" in
  start)
    echo "Starting SQL Server container..."
    docker-compose up -d
    ;;
  stop)
    echo "Stopping SQL Server container..."
    docker-compose down
    ;;
  *)
    echo "Usage: $0 {start|stop}"
    exit 1
    ;;
esac
