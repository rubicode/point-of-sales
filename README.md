# SaaS POS System MVP

A modern, multi-tenant Software-as-a-Service (SaaS) Point of Sale (POS) system MVP built with a decoupled architecture. It features a Rust backend monolith, a Vue 3 + Vuetify 3 frontend, Postgres for primary relational storage, and Redis for stateless JWT active session tracking.

## 🚀 Tech Stack
- **Backend:** [Rust](https://www.rust-lang.org/) (Axum, SQLx, Tower-HTTP, Argon2, Jsonwebtoken)
- **Frontend:** [Vue 3](https://vuejs.org/) (Vite, Pinia, Vue Router, Axios, Vuetify 3)
- **Databases & Caching:** [PostgreSQL](https://www.postgresql.org/), [Redis](https://redis.io/)
- **Orchestration:** [Docker](https://www.docker.com/) & [Docker Compose](https://docs.docker.com/compose/)
- **Testing:** [Playwright](https://playwright.dev/) (E2E Automation Suite)

---

## 🛠️ Local Development Setup

To run the application services locally on your host machine:

### 1. Prerequisites
Ensure you have the following installed:
- Rust (MSRV 1.80+)
- Node.js (v20+) & npm
- PostgreSQL (running locally on port `5432`)
- Redis (running locally on port `6379`, or running via Docker)

### 2. Databases Startup
If you don't have Redis running locally, you can start a lightweight container for it:
```bash
docker run -d --name local-redis -p 6379:6379 redis:alpine
```
Ensure your local PostgreSQL instance is running, and create a database named `pos`:
```bash
createdb -h localhost -U postgres pos
```

### 3. Run Redis on Local
```bash
~/redis/src/redis-server
```

### 4. Run Backend (Axum Monolith)
Navigate to the `backend` directory, create a `.env` file, and start the development server:
```bash
cd backend
cp .env.example .env  # Or create one with: DATABASE_URL=postgres://postgres:password@localhost:5432/pos
cargo run
```
*Note: The backend will automatically run migrations against your database on startup.*

### 5. Run Frontend (Vite App)
Navigate to the `frontend` directory, install the dependencies, and start the Vite dev server:
```bash
cd frontend
npm install
npm run dev
```
The frontend application will be running at `http://localhost:5173`.

### 6. Running E2E Tests Locally
With both backend (`8080`) and frontend (`5173`) running on the host:
```bash
cd frontend
npx playwright test
```

---

## 🐳 Running with Docker Compose (Production Environment)

The entire ecosystem (Postgres, Redis, Backend, and Nginx serving the Frontend) can be started inside containerized environments with a single command. 

To prevent conflicts with local services, the container ports mapped to the host are customized as follows:
- **Frontend (served via Nginx):** Port `80` (accessible at `http://localhost`)
- **Backend (Axum API):** Port `8081` (internal backend port is `8080`)
- **Postgres Database:** Port `5435` (internal database port is `5432`)
- **Redis Session Cache:** Port `6379` (internal redis port is `6379`)

### 1. Build and Start the Cluster
From the root workspace directory, run:
```bash
docker compose up --build -d
```

### 2. Verify Service Statuses
Verify that all four containers are up and running:
```bash
docker compose ps
```
You should see:
```text
NAME                IMAGE                COMMAND                  SERVICE             STATUS              PORTS
pos-backend         pos-backend          "./backend"              backend             up                  0.0.0.0:8081->8080/tcp
pos-frontend        pos-frontend         "/docker-entrypoint.…"   frontend            up                  0.0.0.0:80->80/tcp
pos-postgres        postgres:15-alpine   "docker-entrypoint.s…"   db                  up                  0.0.0.0:5435->5432/tcp
pos-redis           redis:7-alpine       "docker-entrypoint.s…"   redis               up                  0.0.0.0:6379->6379/tcp
```

### 3. Accessing the Application
- Open your browser and navigate to `http://localhost` to view the frontend interface.
- All API requests are automatically routed by Nginx through `http://localhost/api/*` to the Axum backend.

### 4. Monitoring Logs
To inspect real-time log outputs:
```bash
# View all logs
docker compose logs -f

# View backend logs specifically
docker logs -f pos-backend
```

### 5. Running E2E Tests against Docker Compose
You can run Playwright tests against the active docker cluster without starting dev servers on the host:
```bash
cd frontend
BASE_URL=http://localhost npx playwright test
```

### 6. Stopping and Tearing Down the Cluster
- **Stop containers (pauses execution, preserves data)**:
  ```bash
  docker compose stop
  ```
- **Stop and remove containers & networks (preserves database volumes)**:
  ```bash
  docker compose down
  ```
- **Tear down completely (stops, removes containers, networks, and deletes all database volumes/data)**:
  ```bash
  docker compose down -v
  ```
