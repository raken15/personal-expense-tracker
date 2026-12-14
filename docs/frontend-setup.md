# Frontend and Auth0 setup

The frontend uses the Auth0 React SDK with Authorization Code + PKCE and an in-memory token cache. It requests an access token for the API audience and sends it as a bearer token. Tokens are not copied into app storage.

## Configure Auth0

Create or use an Auth0 Single Page Application and configure the allowed callback URLs, logout URLs, and web origins to the exact Vite origin. The default is `http://localhost:5173`; if Vite selects another port, use that origin consistently. Configure the Auth0 API identifier to match the audience used by the API (`AUTH0_AUDIENCE` in `backend/.env`).

## Configure the frontend

Copy `frontend/.env.example` to `frontend/.env.local` and fill in `VITE_AUTH0_DOMAIN`, `VITE_AUTH0_CLIENT_ID`, and `VITE_AUTH0_AUDIENCE`. `VITE_API_URL` defaults to `http://127.0.0.1:3000`. Frontend variables are public browser configuration; do not put secrets in them. Restart Vite after changing these values.

Add the exact frontend origin to `API_ALLOWED_ORIGINS` in `backend/.env`. The sample backend configuration already allows the default `localhost` and `127.0.0.1` Vite origins. Restart the API after changing CORS configuration. CORS allows only the API's configured origins, required methods, and bearer/content headers; it does not allow credentials.

## Start the apps

Start PostgreSQL and the API as described in [local PostgreSQL setup](local-postgres.md), then run these commands in `frontend`:

```powershell
npm ci
npm run dev
```

Without Auth0 settings, the app shows the required configuration keys. With settings configured, sign in and use the overview, categories, and transactions screens. Summary totals remain grouped by currency, transaction amounts are submitted and displayed as decimal strings, and transaction pagination uses the API cursor.
