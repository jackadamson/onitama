import * as lib from './onitamalib';

async function useCardsFromServer() {
  try {
    const response = await fetch('/cards.json', { cache: 'no-store' });
    const contentType = response.headers.get('content-type') || '';
    if (response.ok && contentType.includes('json')) {
      lib.loadCards(await response.text());
    }
  } catch (e) {
    // keep the cards built into the library
  }
}

await useCardsFromServer();

export * from './onitamalib';
