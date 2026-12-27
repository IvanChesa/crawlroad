import { Routes } from '@angular/router';
import { CrawlPage } from './crawl/crawl-page';
import { MapDesk } from './crawl/map-desk';
import { NotRunDesk } from './crawl/not-run-desk';
import { ProblemDesk } from './crawl/problem-desk';
import { QuietDesk } from './crawl/quiet-desk';
import { Home } from './home/home';
import { LivePage } from './live/live-page';

// Each box of the strip is an address: the back button, a bookmark and reloading work. Without a box,
// a wide screen shows the map and a phone shows the strip. src/app/core/place.ts reads these addresses.
export const routes: Routes = [
  { path: '', pathMatch: 'full', component: Home },
  { path: 'now', component: LivePage },
  { path: 'now/map', component: LivePage },
  {
    path: 'crawl/:id',
    component: CrawlPage,
    children: [
      { path: '', pathMatch: 'full', component: MapDesk },
      { path: 'map', component: MapDesk },
      { path: 'problem/:code', component: ProblemDesk },
      { path: 'quiet', component: QuietDesk },
      { path: 'not-run', component: NotRunDesk },
      { path: '**', redirectTo: 'map' },
    ],
  },
  { path: '**', redirectTo: '' },
];
