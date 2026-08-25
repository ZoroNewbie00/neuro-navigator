import { writable, derived, get } from 'svelte/store';
import { debounce } from 'lodash-es';
import { apiFetch } from '$lib/api/client';

export interface Filters {
  sound: string[];
  lighting: string[];
  crowd: string[];
  maxScore: number;
  radiusKm: number;
}

export interface Location {
  id: string;
  name: string;
  category: string;
  lat: number;
  lng: number;
  address?: string;
  current_score: number;
  score_label: string;
  active_tags: { icon: string; label: string }[];
  distance_m?: number;
  last_report_ago?: string;
  ai_briefing?: string;
  is_favourite?: boolean;
}

export const filters = writable<Filters>({
  sound: [],
  lighting: [],
  crowd: [],
  maxScore: 100,
  radiusKm: 2.5,
});

export const userLocation = writable<{ lat: number; lng: number }>({
  lat: 19.0760,
  lng: 72.8777,
});

export const selectedLocationId = writable<string | null>(null);
export const locationsLoading = writable(false);
export const locationsData = writable<Location[]>([]);
export const highlightedIds = writable<string[]>([]);

const doFetch = debounce(async (lat: number, lng: number, f: Filters) => {
  locationsLoading.set(true);
  try {
    const params = new URLSearchParams({
      lat: lat.toString(),
      lng: lng.toString(),
      radius_km: f.radiusKm.toString(),
      max_score: f.maxScore.toString(),
    });
    if (f.sound.length)    params.set('sound', f.sound.join(','));
    if (f.lighting.length) params.set('lighting', f.lighting.join(','));
    if (f.crowd.length)    params.set('crowd', f.crowd.join(','));

    const data = await apiFetch<Location[]>(`/locations?${params}`);
    locationsData.set(data);
  } catch (e) {
    console.error('location fetch failed', e);
  } finally {
    locationsLoading.set(false);
  }
}, 320);

// auto-refetch when filters or user location changes
filters.subscribe((f) => {
  const loc = get(userLocation);
  doFetch(loc.lat, loc.lng, f);
});

userLocation.subscribe((loc) => {
  const f = get(filters);
  doFetch(loc.lat, loc.lng, f);
});

export function toggleTag(category: keyof Pick<Filters, 'sound' | 'lighting' | 'crowd'>, tag: string) {
  filters.update((f) => {
    const current = f[category];
    return {
      ...f,
      [category]: current.includes(tag)
        ? current.filter((t) => t !== tag)
        : [...current, tag],
    };
  });
}

export function scoreColor(score: number): string {
  if (score <= 25) return '#5A8A6A';
  if (score <= 45) return '#7AAE82';
  if (score <= 65) return '#C4923A';
  return '#B05050';
}
