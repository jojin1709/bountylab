FROM node:20-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./
COPY public ./public

# Private data that must never be exposed, and an empty jobs folder.
RUN mkdir -p /app/secret /app/jobs \
    && printf 'FLAG(z1p_sl1p_0ut_0f_th3_3xtr4ct10n_d1r)\n' > /app/secret/flag.txt

EXPOSE 8080
CMD ["node", "server.js"]
