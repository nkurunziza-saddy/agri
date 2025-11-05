# AgaciroNet - Smart Cooperative Network for Smallholder Farmers

A digital platform connecting farmers, cooperatives, and buyers with AI-driven insights on pricing, yields, and logistics efficiency.

## 🌾 Overview

AgaciroNet (from "agaciro" = dignity/value) is designed to modernize cooperative management in Rwanda by providing:
- Digital co-op management with member tracking
- Real-time market board connecting farmers and buyers
- AI-powered insights (Phase 2) for yield predictions and price forecasting
- Mobile-first PWA interface for low-connectivity areas

## 🏗️ Architecture

### Tech Stack

- **Frontend**: Next.js 14+ (React Server Components, Tailwind CSS, PWA)
- **Backend**: Rust (Axum web framework)
- **Database**: PostgreSQL (core data) + Redis (cache)
- **Deployment**: Docker + Fly.io + GitHub Actions CI/CD
- **AI Integration**: OpenAI API (Phase 2 - placeholder structure ready)

### Project Structure

```
agri/
├── backend/              # Rust/Axum API server
│   ├── src/
│   │   ├── handlers/     # Request handlers
│   │   ├── routes/       # API route definitions
│   │   ├── models/       # Data models
│   │   ├── middleware/   # Auth middleware
│   │   └── services/     # Business logic & AI services
│   ├── migrations/        # SQLx database migrations
│   └── Cargo.toml
├── frontend/             # Next.js application
│   ├── app/              # Next.js App Router pages
│   ├── components/       # React components
│   ├── lib/              # Utilities & API client
│   └── package.json
├── docker-compose.yml     # Local development environment
└── .github/workflows/    # CI/CD pipelines
```

## 🚀 Quick Start

### Prerequisites

- Rust 1.75+
- Node.js 20+
- Docker & Docker Compose
- PostgreSQL 15+ (if not using Docker)
- Redis 7+ (if not using Docker)

### Local Development

1. **Clone and setup environment**:

```bash
git clone <repository-url>
cd agri
```

2. **Backend setup**:

```bash
cd backend
cp .env.example .env
# Edit .env with your database credentials
```

3. **Frontend setup**:

```bash
cd frontend
npm install
```

4. **Start services with Docker Compose**:

```bash
docker-compose up
```

This will start:
- PostgreSQL on `localhost:5432`
- Redis on `localhost:6379`
- Backend API on `http://localhost:3001`
- Frontend on `http://localhost:3000`

### Manual Setup (without Docker)

**Backend**:
```bash
cd backend
cargo build
cargo run
```

**Frontend**:
```bash
cd frontend
npm run dev
```

## 📚 API Documentation

### Authentication

All protected endpoints require a JWT token in the Authorization header:
```
Authorization: Bearer <token>
```

### Endpoints

#### Auth
- `POST /api/auth/register` - Register new user
- `POST /api/auth/login` - Login and get token
- `GET /api/auth/me` - Get current user info
- `POST /api/auth/refresh` - Refresh token

#### Cooperatives
- `GET /api/coops` - List all cooperatives
- `GET /api/coops/:id` - Get cooperative details
- `POST /api/coops` - Create cooperative (Admin only)
- `PUT /api/coops/:id` - Update cooperative
- `GET /api/coops/:id/members` - Get cooperative members

#### Farmers
- `GET /api/farmers` - List farmers (filtered by role)
- `GET /api/farmers/:id` - Get farmer details
- `POST /api/farmers` - Create farmer (Co-op Admin)
- `PUT /api/farmers/:id` - Update farmer

#### Crops
- `GET /api/crops` - List all crops
- `POST /api/crops` - Create crop type (Admin only)

#### Harvests
- `GET /api/harvests` - List harvests (filtered by role)
- `POST /api/harvests` - Create harvest record
- `GET /api/harvests/stats` - Get harvest statistics

#### Sales
- `GET /api/sales` - List sales (filtered by role)
- `POST /api/sales` - Create sale (Co-op Admin)
- `GET /api/sales/stats` - Get sales statistics

#### Marketplace (Public)
- `GET /api/marketplace` - Browse all available listings
- `GET /api/marketplace/coops/:id/listings` - Get cooperative listings

#### Analytics
- `GET /api/analytics/summary` - Get dashboard summary
- `GET /api/analytics/earnings` - Get earnings by farmer

#### AI (Phase 2 - Placeholder)
- `GET /api/ai/yield-predict` - Yield prediction (coming in Phase 2)
- `GET /api/ai/price-forecast` - Price forecasting (coming in Phase 2)
- `GET /api/ai/crop-recommendations` - Crop recommendations (coming in Phase 2)

## 👥 User Roles

1. **Admin** - System-wide access, can create co-ops and crops
2. **Co-op Admin** - Manage their cooperative, create farmers, record sales
3. **Farmer** - Log harvests, view own earnings and data
4. **Buyer** - Browse marketplace, view cooperative listings

## 🔒 Environment Variables

### Backend (.env)

```env
DATABASE_URL=postgresql://user:password@localhost:5432/agacironet
REDIS_URL=redis://localhost:6379
JWT_SECRET=your-secret-key-min-32-chars
JWT_EXPIRATION_HOURS=24
CORS_ORIGIN=http://localhost:3000
SERVER_PORT=3001
RUST_LOG=debug
```

### Frontend (.env.local)

```env
NEXT_PUBLIC_API_URL=http://localhost:3001
```

## 🐳 Docker Commands

```bash
# Start all services
docker-compose up

# Start in background
docker-compose up -d

# View logs
docker-compose logs -f

# Stop services
docker-compose down

# Rebuild containers
docker-compose up --build
```

## 🚢 Deployment

### Fly.io Deployment

1. Install Fly CLI: `curl -L https://fly.io/install.sh | sh`

2. **Backend deployment**:
```bash
cd backend
fly launch
fly secrets set JWT_SECRET=<your-secret>
fly secrets set DATABASE_URL=<your-db-url>
fly deploy
```

3. **Frontend deployment**:
```bash
cd frontend
fly launch
fly secrets set NEXT_PUBLIC_API_URL=<backend-url>
fly deploy
```

### CI/CD

The project includes GitHub Actions workflows for:
- Automated testing on push/PR
- Automatic deployment to Fly.io on main branch merge

Set these GitHub secrets:
- `FLY_API_TOKEN` - Your Fly.io API token

## 📱 PWA Features

- Offline support with service worker
- Installable on mobile devices
- Offline queue for harvest/sale submissions
- Auto-sync when connection restored

## 🔮 Phase 2 - AI Integration

The project includes placeholder structure for Phase 2 AI features:
- Yield prediction based on historical data
- Price forecasting using market trends
- Crop recommendations based on location/season

To implement:
1. Add OpenAI API key to backend environment
2. Implement services in `backend/src/services/ai/`
3. Update route handlers in `backend/src/routes/ai.rs`

## 🧪 Testing

**Backend**:
```bash
cd backend
cargo test
```

**Frontend**:
```bash
cd frontend
npm run lint
npm run build
```

## 📝 License

MIT License - see LICENSE file for details

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## 📞 Support

For issues and questions, please open an issue on GitHub.

---

Built with ❤️ for Rwandan smallholder farmers

