// @vitest-environment happy-dom

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { initialize } from '@/extensions/video.ts';

class FakeIntersectionObserver {
  static instances: FakeIntersectionObserver[] = [];

  private readonly callback: IntersectionObserverCallback;
  readonly options: IntersectionObserverInit | undefined;

  constructor(callback: IntersectionObserverCallback, options?: IntersectionObserverInit) {
    this.callback = callback;
    this.options = options;
    FakeIntersectionObserver.instances.push(this);
  }

  observe = vi.fn();

  unobserve = vi.fn();
  disconnect = vi.fn();

  trigger(target: Element, isIntersecting = true): void {
    this.callback(
      [{ target, isIntersecting } as IntersectionObserverEntry],
      this as unknown as IntersectionObserver,
    );
  }
}

describe('video extension', () => {
  beforeEach(() => {
    FakeIntersectionObserver.instances = [];
    vi.stubGlobal('IntersectionObserver', FakeIntersectionObserver);
  });

  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('returns a no-op disposer without creating an observer when there are no videos', () => {
    const disposer = initialize(document.createElement('div'));

    expect(FakeIntersectionObserver.instances).toHaveLength(0);
    expect(() => disposer()).not.toThrow();
  });

  it('observes every video with the expected root margin', () => {
    const root = document.createElement('div');
    const first = document.createElement('video');
    const second = document.createElement('video');
    root.append(first, second);

    initialize(root);

    const observer = FakeIntersectionObserver.instances[0];
    expect(FakeIntersectionObserver.instances).toHaveLength(1);
    expect(observer?.options).toEqual({ rootMargin: '30% 0%' });
    expect(observer?.observe.mock.calls).toEqual([[first], [second]]);
  });

  it('sets the poster and installs the ended behavior only when a video intersects', () => {
    const root = document.createElement('div');
    const video = document.createElement('video');
    video.dataset['poster'] = 'poster-from-data.jpg';
    Object.defineProperty(video, 'currentTime', { configurable: true, writable: true, value: 4 });
    root.append(video);

    initialize(root);
    const observer = FakeIntersectionObserver.instances[0];
    observer?.trigger(video, false);

    expect(video.poster).not.toBe('poster-from-data.jpg');
    expect(observer?.unobserve).not.toHaveBeenCalled();

    observer?.trigger(video);
    expect(video.poster).toContain('poster-from-data.jpg');
    expect(observer?.unobserve).toHaveBeenCalledExactlyOnceWith(video);

    video.dispatchEvent(new Event('ended'));
    expect(video.currentTime).toBe(0.2);
  });

  it('uses the existing poster when no data poster is provided', () => {
    const root = document.createElement('div');
    const video = document.createElement('video');
    video.poster = 'existing-poster.jpg';
    root.append(video);

    initialize(root);
    FakeIntersectionObserver.instances[0]?.trigger(video);

    expect(video.poster).toContain('existing-poster.jpg');
  });

  it('disconnects the observer and removes ended listeners when disposed', () => {
    const root = document.createElement('div');
    const video = document.createElement('video');
    Object.defineProperty(video, 'currentTime', { configurable: true, writable: true, value: 6 });
    root.append(video);

    const dispose = initialize(root);
    const observer = FakeIntersectionObserver.instances[0];
    observer?.trigger(video);
    dispose();

    expect(observer?.disconnect).toHaveBeenCalledOnce();
    video.dispatchEvent(new Event('ended'));
    expect(video.currentTime).toBe(6);
  });
});
