// @ts-check
import { test, expect } from '@playwright/test';

/*
dioxus-sdk serializes persistent storage entries via custom method using serde and zlib. See dioxus-sdk/src/storage/mod.rs::serde_to_string.
It is not feasible to reconstruct this serialization from a JSON string within the tests.
Instead, create the desired persistent storage entry in the web version of the app and copy the serialized value from the browser's local storage to the test.
Additionally add the human readable JSON string as a comment to improve readability of the test.

esps = 78da8dcac10d80200c05d0f4e2245e9bf06d1519c0a3898913186c7760232eecc068acc0fdd19a32e21924311084d5a2f17740f997dd364736779d42bd52a3e52ed7fb6000a30716ce
esps = {
    "esps": {
      "9c178039-1103-4e7e-a614-d35e2f1ceff4": {
        "id": "9c178039-1103-4e7e-a614-d35e2f1ceff4",
        "ip": "192.168.1.173",
        "name": "MyESP1",
      },
    }
  }

*/

test('dummy test', async ({ page }) => {

  await page.addInitScript(() => {
    localStorage.setItem('esps', '78da8dcac10d80200c05d0f4e2245e9bf06d1519c0a3898913186c7760232eecc068acc0fdd19a32e21924311084d5a2f17740f997dd364736779d42bd52a3e52ed7fb6000a30716ce');
  });
  await page.goto('http://127.0.0.1:8080/devices');

  // Expect a title "to contain" a substring.
  await expect(page).toHaveTitle(/Playwright/);
});
