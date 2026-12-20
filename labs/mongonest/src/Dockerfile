FROM node:22-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./
COPY public ./public

# Unprivileged runtime user.
USER node

EXPOSE 8080
CMD ["node", "server.js"]
