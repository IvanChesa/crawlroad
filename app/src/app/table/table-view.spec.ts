import { TableView } from './table-view';

describe('how the table was left', () => {
  it('is kept for the crawls of the same site, and not for another one', () => {
    const view = new TableView();
    view.enter('a.example', false);
    view.text.set('boots');
    view.answer.set('broken');
    view.enter('a.example', false);
    expect(view.text()).toBe('boots');
    view.enter('b.example', false);
    expect([view.text(), view.answer()]).toEqual(['', 'all']);
  });

  it('has the order of arrival only while the crawl runs', () => {
    const view = new TableView();
    view.enter('a.example', true);
    expect(view.order().by).toBe('arrival');
    view.enter('a.example', false);
    expect(view.order()).toEqual({ by: 'issues', direction: -1 });
    view.order.set({ by: 'url', direction: 1 });
    view.enter('a.example', true);
    expect(view.order().by).toBe('url');
  });
});
