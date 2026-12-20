FROM node:22-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./
COPY public ./public

# Run as the unprivileged node user (no root in the container).
USER node

EXPOSE 8080
CMD ["node", "server.js"]
