import { test, expect } from '@playwright/test';
import * as constants from './constants.js';

test('add aquarium', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/aquariums');

    // Create aquarium
    await page.getByTestId('button-aquarium-add').click();
    await page.getByTestId('input-aquarium-name').click();
    await page.getByTestId('input-aquarium-name').fill('Aquarium1');
    await page.getByTestId('checkbox-aquarium-volume-as-dimensions').check();
    await page.getByTestId('input-aquarium-length').click();
    await page.getByTestId('input-aquarium-length').fill('90');
    await page.getByTestId('input-aquarium-width').click();
    await page.getByTestId('input-aquarium-width').fill('40');
    await page.getByTestId('input-aquarium-height').click();
    await page.getByTestId('input-aquarium-height').fill('50');
    await page.getByTestId('input-aquarium-floor-height').click();
    await page.getByTestId('input-aquarium-floor-height').fill('6');
    await page.getByTestId('input-aquarium-min-temp').click();
    await page.getByTestId('input-aquarium-min-temp').fill('20');
    await page.getByTestId('input-aquarium-max-temp').click();
    await page.getByTestId('input-aquarium-max-temp').fill('26');
    await page.getByTestId('button-aquarium-save').click();
    await expect(page.getByTestId('table-aquariums')).toContainText('Aquarium1');

    // Assert aquarium to contain expected values
    await page.getByTestId('button-aquarium-edit').click();
    await expect(page.getByTestId('input-aquarium-name')).toHaveValue('Aquarium1');
    await expect(page.getByTestId('input-aquarium-volume')).toHaveValue('180');
    await expect(page.getByTestId('input-aquarium-floor-height')).toHaveValue('6');
    await expect(page.getByTestId('input-aquarium-min-temp')).toHaveValue('20');
    await expect(page.getByTestId('input-aquarium-max-temp')).toHaveValue('26');
    await page.getByTestId('button-aquarium-save').click();

    // Assert delete aquarium works
    await page.getByTestId('button-aquarium-delete').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-aquariums')).not.toContainText('Aquarium1');
});

test('esp mapping', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
        localStorage.setItem(constants.STORAGE_KEY_AQUARIUMS, constants.AQUARIUMS_FOR_SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/aquariums');

    // Assert mapped ESP is not selectable for other aquarium
    await page.getByRole('row', { name: 'Aquarium2 Edit Delete' }).getByTestId('button-aquarium-edit').click();
    expect(page.getByText('ESP1 (192.168.1.173)')).not.toBeVisible();
    await page.getByTestId('button-aquarium-save').click();

    // Remove existing mapping
    await page.getByRole('row', { name: 'Aquarium1 Edit Delete' }).getByTestId('button-aquarium-edit').click();
    await expect(page.getByRole('checkbox', { name: 'ESP1 (192.168.1.173)' })).toBeChecked();
    await page.getByRole('checkbox', { name: 'ESP1 (192.168.1.173)' }).uncheck();
    await page.getByTestId('button-aquarium-save').click();

    // Assert unmapped ESP is selectable
    await page.getByRole('row', { name: 'Aquarium2 Edit Delete' }).getByTestId('button-aquarium-edit').click();
    await expect(page.getByText('ESP1 (192.168.1.173)')).toBeVisible();
});