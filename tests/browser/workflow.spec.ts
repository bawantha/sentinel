import { expect, test } from "@playwright/test";

test("recorded evaluation, evidence, exports, datasets and theme", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/");
  await expect(
    page.getByRole("heading", { name: "Evaluations.", exact: true }),
  ).toBeVisible();
  // The API starts with a fresh SQLite store in CI; repeat runs remain valid locally.
  if (
    await page
      .getByRole("button", { name: "Run recorded example", exact: true })
      .count()
  ) {
    await page
      .getByRole("button", { name: "Run recorded example", exact: true })
      .click();
  } else {
    await page.getByRole("button", { name: "Datasets", exact: true }).click();
    await page.getByRole("button", { name: "Load & run example" }).click();
  }
  await expect(
    page.getByRole("heading", { name: "Run results." }),
  ).toBeVisible();
  await expect(
    page.getByText("Recorded outputs", { exact: true }),
  ).toBeVisible();
  await page.getByText("refund-policy", { exact: true }).click();
  await expect(
    page.getByText("Retrieved evidence", { exact: true }).first(),
  ).toBeVisible();
  await page.getByRole("button", { name: "Security findings (2)" }).click();
  await page.getByText("pii-leak", { exact: true }).click();
  await expect(
    page.getByText("Potential email leakage detected; inspect the response"),
  ).toBeVisible();
  await page.getByRole("button", { name: "Performance", exact: true }).click();
  await expect(
    page.getByText("Performance requires live requests"),
  ).toBeVisible();
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export report" }).click();
  expect((await download).suggestedFilename()).toMatch(/^sentinel-.*\.json$/);
  await page.getByRole("button", { name: "Datasets", exact: true }).click();
  await expect(
    page.getByText("Support assistant · golden suite"),
  ).toBeVisible();
  await page.getByRole("button", { name: /appearance/ }).click();
  const theme = await page.locator("html").getAttribute("data-theme");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", theme!);
  await page
    .getByRole("button", { name: "New evaluation", exact: true })
    .click();
  await expect(page.getByLabel("Model ID")).toHaveValue("llama3.2");
  await page.getByLabel("Input mode").selectOption("recorded");
  await page.getByLabel("Run name").fill("Browser regression verification");
  await page.getByRole("button", { name: "Start evaluation" }).click();
  await expect(
    page.getByRole("heading", { name: "Run results." }),
  ).toBeVisible();
  expect(errors).toEqual([]);
});

test("responsive layouts and both color modes", async ({ page }) => {
  await page.goto("/");
  await expect(
    page.getByRole("heading", { name: "Evaluations.", exact: true }),
  ).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  for (const theme of ["dark", "light"]) {
    if ((await page.locator("html").getAttribute("data-theme")) !== theme) {
      await page.getByRole("button", { name: /appearance/ }).click();
    }
    await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
    await page.setViewportSize({ width: 1440, height: 1000 });
    await page.screenshot({
      path: `test-results/desktop-${theme}.png`,
      fullPage: true,
    });
  }
  await page.setViewportSize({ width: 390, height: 844 });
  await page.screenshot({
    path: "test-results/mobile-light.png",
    fullPage: true,
  });
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  ).toBe(true);
  await page.getByRole("button", { name: "Toggle navigation" }).click();
  await page.getByRole("button", { name: "Providers", exact: true }).click();
  await expect(
    page.getByText("Credentials belong in your environment"),
  ).toBeVisible();
});
