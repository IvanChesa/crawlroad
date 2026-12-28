import { placeOf } from './place';

it('reads an address', () => {
  expect(placeOf('/')).toMatchObject({ screen: 'home' });
  expect(placeOf('/now')).toMatchObject({ screen: 'live', box: 'map', side: 'strip' });
  expect(placeOf('/now/map?url=3')).toMatchObject({ screen: 'live', box: 'map', side: 'desk' });
  expect(placeOf('/crawl/ab%2Fc')).toEqual({
    screen: 'crawl',
    id: 'ab/c',
    box: 'map',
    side: 'strip',
  });
  expect(placeOf('/crawl/x/problem/no-title?url=1')).toEqual({
    screen: 'crawl',
    id: 'x',
    box: 'problem/no-title',
    side: 'desk',
  });
});
