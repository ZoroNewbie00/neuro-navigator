FROM node:20-alpine AS builder

WORKDIR /app
COPY package*.json ./
RUN npm ci

COPY . .

# Vite inlines VITE_* at build time, so they must be set before the build
ARG VITE_API_URL
ARG VITE_WS_URL
ARG VITE_MAPBOX_TOKEN
ARG VITE_VAPID_PUBLIC_KEY
ENV VITE_API_URL=$VITE_API_URL     VITE_WS_URL=$VITE_WS_URL     VITE_MAPBOX_TOKEN=$VITE_MAPBOX_TOKEN     VITE_VAPID_PUBLIC_KEY=$VITE_VAPID_PUBLIC_KEY

RUN npm run build

FROM node:20-alpine

WORKDIR /app
COPY --from=builder /app/build ./build
COPY --from=builder /app/package.json .
RUN npm ci --production

EXPOSE 3000
ENV NODE_ENV=production
CMD ["node", "build"]
