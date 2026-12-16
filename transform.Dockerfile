# Local stand-in for Dataform runs: compiles the project and executes it against the emulator.
FROM node:24-slim
RUN apt-get update && apt-get install -y --no-install-recommends python3 && rm -rf /var/lib/apt/lists/* && npm install -g @dataform/cli@3.2.1
WORKDIR /app
COPY dataform ./dataform
COPY scripts ./scripts
COPY sql ./sql
RUN sed -i 's|npx --yes @dataform/cli@3.2.1 compile|dataform compile|' scripts/transform.py
CMD ["python3", "scripts/transform.py", "--loop", "60"]
