/**
 * The text of each item of a flex or grid list whose top is not at the height of the item before it,
 * when the two are side by side. Runs in the page.
 *
 * @returns {string[]}
 */
export function unevenItems() {
	const tolerance = 1;
	return [...document.querySelectorAll('li + li')]
		.filter((element) => {
			const box = element.getBoundingClientRect();
			const before = element.previousElementSibling.getBoundingClientRect();
			const sideBySide = /flex|grid/.test(getComputedStyle(element.parentElement).display);
			const sameRow = box.top < before.bottom - tolerance && before.top < box.bottom - tolerance;
			return sideBySide && sameRow && Math.abs(box.top - before.top) > tolerance;
		})
		.map((element) => element.textContent.trim().replace(/\s+/g, ' '));
}
