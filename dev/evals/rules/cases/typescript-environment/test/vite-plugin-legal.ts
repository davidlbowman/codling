import { loadEnv, type Plugin } from 'vite';

export function legal(): Plugin {
  let imprint = '';
  return {
    name: 'legal',
    config(_config, { mode }) {
      imprint = loadEnv(mode, process.cwd(), 'LEGAL_').LEGAL_IMPRINT ?? ''; //~
      return { define: { __IMPRINT__: JSON.stringify(imprint) } };
    },
    transformIndexHtml(html) {
      return html.replace('%IMPRINT%', imprint);
    },
    configureServer(server) {
      const { VITE_HOST: host } = server.config.env; //?
      server.middlewares.use('/imprint', (_request, response) => {
        response.end(`${imprint} (${host ?? 'localhost'})`);
      });
    },
  };
}
