import { createServer } from 'node:http';
import { AddressInfo } from 'node:net';

export interface Reply {
  status?: number;
  type?: string;
  headers?: Record<string, string>;
  body?: string;
}
/** What there is at each path. What is not here answers 404. */
export type Routes = Record<string, Reply>;

/** An answer that waits until the test lets it go. */
export interface Held {
  /** Somebody has asked for it. */
  asked: Promise<void>;
  letGo: () => void;
}

/** A web site of this computer, for the program to crawl it. */
export class Site {
  /** `127.0.0.1:50123`, as somebody writes it and as the application calls it. */
  readonly name: string;
  readonly origin: string;
  readonly close: () => Promise<void>;
  private readonly held = new Map<string, { asked: () => void; go: Promise<void> }>();

  private constructor(
    port: number,
    private routes: Routes,
    close: () => Promise<void>,
  ) {
    this.name = `127.0.0.1:${port}`;
    this.origin = `http://${this.name}`;
    this.close = close;
  }

  static async open(routes: (origin: string) => Routes): Promise<Site> {
    const server = createServer((request, response) => {
      const path = request.url ?? '/';
      const held = site.held.get(path);
      held?.asked();
      void (held?.go ?? Promise.resolve()).then(() => {
        const {
          status = 200,
          type = 'text/html; charset=utf-8',
          headers,
          body = '',
        } = site.routes[path] ?? { status: 404, body: 'There is nothing here.' };
        response.writeHead(status, { 'Content-Type': type, ...headers }).end(body);
      });
    });
    await new Promise<void>((open) => server.listen(0, '127.0.0.1', open));
    const { port } = server.address() as AddressInfo;
    const site: Site = new Site(port, {}, async () => {
      server.closeAllConnections();
      await new Promise((closed) => server.close(closed));
    });
    site.routes = routes(site.origin);
    return site;
  }

  /** From now on it is another version of the site, at the same address. */
  becomes(routes: (origin: string) => Routes): void {
    this.routes = routes(this.origin);
  }

  /** The crawl cannot end until this answer is let go. */
  hold(path: string): Held {
    let asked!: () => void;
    let letGo!: () => void;
    const wasAsked = new Promise<void>((done) => (asked = done));
    const go = new Promise<void>((done) => (letGo = done));
    this.held.set(path, { asked, go });
    return { asked: wasAsked, letGo };
  }
}
