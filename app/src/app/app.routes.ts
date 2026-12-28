import { Routes } from '@angular/router';
import { ChangesDesk } from './changes/changes-desk';
import { CrawlPage } from './crawl/crawl-page';
import { MapDesk } from './crawl/map-desk';
import { NotRunDesk } from './crawl/not-run-desk';
import { ProblemDesk } from './crawl/problem-desk';
import { QuietDesk } from './crawl/quiet-desk';
import { FinishDesk } from './finish/finish-desk';
import { Home } from './home/home';
import { LiveDesk } from './live/live-desk';
import { LivePage } from './live/live-page';
import { UrlsDesk } from './table/urls-desk';

// Each box of the strip is an address: the back button, a bookmark and reloading work. Without a box,
// a wide screen shows the map and a phone shows the strip. src/app/core/place.ts reads these addresses.
export const routes: Routes = [
  { path: '', pathMatch: 'full', component: Home },
  {
    path: 'now',
    component: LivePage,
    children: [
      { path: '', pathMatch: 'full', component: LiveDesk },
      { path: 'map', component: LiveDesk },
      { path: 'urls', component: UrlsDesk, data: { isLive: true } },
      { path: '**', redirectTo: 'map' },
    ],
  },
  {
    path: 'crawl/:id',
    component: CrawlPage,
    children: [
      { path: '', pathMatch: 'full', component: MapDesk },
      { path: 'map', component: MapDesk },
      { path: 'urls', component: UrlsDesk },
      { path: 'changes', component: ChangesDesk },
      { path: 'problem/:code', component: ProblemDesk },
      { path: 'quiet', component: QuietDesk },
      { path: 'not-run', component: NotRunDesk },
      { path: 'finish', component: FinishDesk },
      { path: '**', redirectTo: 'map' },
    ],
  },
  { path: '**', redirectTo: '' },
];
