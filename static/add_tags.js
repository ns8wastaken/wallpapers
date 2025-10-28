const tagInput = document.getElementById("tagInput");
const tagList = document.getElementById("tags");
const hiddenTags = document.getElementById("hiddenTags");
let tags = [];

function renderTags() {
    tagList.innerHTML = "";

    tags.forEach((tag, index) => {
        const li = document.createElement("li");
        li.textContent = tag;

        const button = document.createElement("button");
        button.textContent = "×";
        button.className = "remove-tag"
        button.addEventListener("click", () => {
            tags.splice(index, 1);
            renderTags();
        });

        li.appendChild(button);
        tagList.appendChild(li);
    });

    hiddenTags.value = tags.join(',');
}

tagInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
        e.preventDefault();

        const tag = tagInput.value.trim();
        if (tag && !tags.includes(tag)) {
            tags.push(tag);
            renderTags();
        }

        tagInput.value = "";
    }
});
