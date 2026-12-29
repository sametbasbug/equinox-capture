import type { APIRoute } from 'astro';

export const GET: APIRoute = ({ site }) => new Response([
  'User-agent: *',
  'Disallow: /install/',
  'Disallow: /latest/',
  'Disallow: /snapshots/',
  `Sitemap: ${new URL('/sitemap.xml', site)}`,
  '',
].join('\n'), { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
