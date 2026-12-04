# Image du frontend (publiée sur GHCR par la CI) : build Vite servi par nginx.
#   docker build --build-arg VITE_API_URL=https://api.example.com -t room-booking-web .
#   docker run -p 8080:80 room-booking-web
# VITE_API_URL est figée dans le JavaScript au moment du build.

# ---- build ----
FROM node:24-alpine AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
ARG VITE_API_URL=http://127.0.0.1:3000
ENV VITE_API_URL=$VITE_API_URL
RUN npm run build

# ---- runtime ----
FROM nginx:1-alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/dist /usr/share/nginx/html
EXPOSE 80
