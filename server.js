import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(__dirname, 'www');
const INDEX_FILE = path.join(ROOT, 'index.html');
const PORT = Number(process.env.PORT) || 8080;

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
  '.webmanifest': 'application/manifest+json; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.woff2': 'font/woff2',
};

const KNOWN_ROUTES = new Set([
  '/',
  '/work',
  '/about',
  '/lab',
  '/contact',
  '/work/precislide',
  '/work/algorithm-arena-v2',
  '/work/household-electricity-forecasting',
  '/work/botkeep',
]);

function setSecurityHeaders(res) {
  res.setHeader('X-Content-Type-Options', 'nosniff');
  res.setHeader('X-Frame-Options', 'DENY');
  res.setHeader('Referrer-Policy', 'strict-origin-when-cross-origin');
  res.setHeader('Strict-Transport-Security', 'max-age=31536000; includeSubDomains');
}

function sendFile(res, filePath, contentType, cacheControl, statusCode, isHead) {
  fs.stat(filePath, (err, stat) => {
    if (err || !stat.isFile()) {
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Not Found');
      return;
    }
    setSecurityHeaders(res);
    res.writeHead(statusCode, {
      'Content-Type': contentType,
      'Content-Length': stat.size,
      'Cache-Control': cacheControl,
    });
    if (isHead) {
      res.end();
      return;
    }
    fs.createReadStream(filePath).pipe(res);
  });
}

const server = http.createServer((req, res) => {
  const urlPath = (req.url || '/').split('?')[0];
  const isHead = req.method === 'HEAD';
  if (req.method !== 'GET' && !isHead) {
    setSecurityHeaders(res);
    res.writeHead(405, { 'Content-Type': 'text/plain; charset=utf-8' });
    res.end('Method Not Allowed');
    return;
  }

  let decoded;
  try {
    decoded = decodeURIComponent(urlPath);
  } catch {
    res.writeHead(400);
    res.end('Bad Request');
    return;
  }

  // Normalize trailing slash (except root) for consistent canonical URLs
  if (decoded.length > 1 && decoded.endsWith('/')) {
    const clean = decoded.replace(/\/+$/, '');
    const qs = (req.url || '').includes('?') ? (req.url || '').slice((req.url || '').indexOf('?')) : '';
    setSecurityHeaders(res);
    res.writeHead(301, { Location: clean + qs });
    res.end();
    return;
  }

  const relativePath = decoded === '/' ? 'index.html' : decoded.replace(/^\/+/, '');
  const resolved = path.resolve(ROOT, relativePath);

  if (!resolved.startsWith(ROOT + path.sep) && resolved !== ROOT) {
    res.writeHead(403);
    res.end('Forbidden');
    return;
  }

  fs.stat(resolved, (err, stat) => {
    if (!err && stat.isFile()) {
      const ext = path.extname(resolved).toLowerCase();
      const contentType = MIME_TYPES[ext] || 'application/octet-stream';
      const cacheControl =
        ext === '.wasm' || ext === '.js' || ext === '.css' || ext === '.html'
          ? 'public, max-age=0, must-revalidate'
          : 'public, max-age=3600';
      sendFile(res, resolved, contentType, cacheControl, 200, isHead);
      return;
    }

    // Missing asset with file extension -> genuine 404 (never serve HTML for broken .js/.wasm/.css)
    if (path.extname(decoded)) {
      setSecurityHeaders(res);
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Not Found');
      return;
    }

    // Clean SPA route -> 200 for known routes, 404 status with app shell for unknown routes
    const status = KNOWN_ROUTES.has(decoded) ? 200 : 404;
    sendFile(res, INDEX_FILE, 'text/html; charset=utf-8', 'public, max-age=60', status, isHead);
  });
});

server.listen(PORT, '0.0.0.0', () => {
  console.log(`Serving Ritesh Kumar 3D portfolio on http://0.0.0.0:${PORT}`);
});
