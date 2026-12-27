// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { type Api, ApiError } from "../api/api.ts";
import { fakeApi } from "../api/fake.ts";
import { App } from "../app.tsx";
import { LanguageProvider } from "../texts/language.tsx";

const MEGABYTE = 1024 * 1024;

beforeEach(() => {
  localStorage.setItem("billhound-language", "en");
  // jsdom does not have these two.
  URL.createObjectURL = vi.fn(() => "blob:preview");
  URL.revokeObjectURL = vi.fn();
});
afterEach(cleanup);

function open(changes: Partial<Api> = {}) {
  const api = { ...fakeApi(), ...changes };
  const create = vi.spyOn(api, "createInvoice");
  const upload = vi.spyOn(api, "uploadPdf");
  render(
    <LanguageProvider>
      <App api={api} />
    </LanguageProvider>,
  );
  return { create, upload };
}

function pdf(name = "march.pdf", bytes = 10) {
  return new File([new Uint8Array(bytes)], name, { type: "application/pdf" });
}

/** Ignores the accept filter, because a person can also skip it. */
const choose = (file: File) => userEvent.setup({ applyAccept: false }).upload(screen.getByLabelText("Choose a PDF"), file);
const click = (name: string) => userEvent.click(screen.getByRole("button", { name }));

test("the PDF is shown first and sent only after a click", async () => {
  const { create, upload } = open();
  const file = pdf();
  await choose(file);
  expect(screen.getByTitle("Preview of the PDF").getAttribute("src")).toBe("blob:preview");
  expect(create).not.toHaveBeenCalled();

  await click("Send");
  expect(await screen.findByText("Invoice sent. It is in the list below.")).toBeTruthy();
  expect(create).toHaveBeenCalledWith("march.pdf");
  expect(upload).toHaveBeenCalledWith(expect.stringMatching(/^fake:/), file);
  expect(await screen.findByRole("cell", { name: "march.pdf" })).toBeTruthy();
  expect(URL.revokeObjectURL).toHaveBeenCalledWith("blob:preview");
});

test("cancel sends nothing", async () => {
  const { create } = open();
  await choose(pdf());
  await click("Cancel");
  expect(screen.getByLabelText("Choose a PDF")).toBeTruthy();
  expect(create).not.toHaveBeenCalled();
});

test.each([
  ["another type", new File(["hello"], "photo.png", { type: "image/png" }), "This file is not a PDF."],
  ["over 10 MB", pdf("big.pdf", 10 * MEGABYTE + 1), "This file is over 10 MB."],
])("a file of %s is rejected", async (_, file, message) => {
  open();
  await choose(file);
  expect(screen.getByRole("alert").textContent).toBe(message);
  expect(screen.queryByRole("button", { name: "Send" })).toBeNull();
});

test("a file of exactly 10 MB is accepted", async () => {
  open();
  await choose(pdf("limit.pdf", 10 * MEGABYTE));
  expect(screen.getByRole("button", { name: "Send" })).toBeTruthy();
});

test("a long file name is cut to the limit of the API", async () => {
  const { create } = open();
  await choose(pdf(`${"é".repeat(230)}.pdf`));
  await click("Send");
  expect(create).toHaveBeenCalledWith("é".repeat(200));
});

test("after a failed upload the person can send it again as a new invoice", async () => {
  const { create } = open({
    uploadPdf: vi.fn<Api["uploadPdf"]>().mockRejectedValueOnce(new ApiError("unavailable")).mockResolvedValue(),
  });
  await choose(pdf());
  await click("Send");
  expect((await screen.findByRole("alert")).textContent).toMatch(/^The invoice was not sent\./);

  await click("Send");
  expect(await screen.findByText("Invoice sent. It is in the list below.")).toBeTruthy();
  expect(create).toHaveBeenCalledTimes(2);
});

test("the buttons wait while the file is sent", async () => {
  open({ uploadPdf: () => new Promise(() => {}) });
  await choose(pdf());
  await click("Send");
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Sending" }).disabled).toBe(true);
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Cancel" }).disabled).toBe(true);
});
