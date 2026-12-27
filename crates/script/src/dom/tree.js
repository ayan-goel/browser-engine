((api, element, page, index, checked) => {
    "use strict";
    // Only the original document has no element handle. Validate every
    // other receiver even when a null argument would return false.
    function contains(node) {
        const root = this === page ? undefined : index(this);
        if (!arguments.length) throw new TypeError("missing node");
        if (node == null) return false;
        if (node === page) return this === page;
        return checked(api.contains(root, index(node)));
    }

    function connected() {
        return this === page || checked(api.contains(undefined, index(this)));
    }

    function owner() {
        if (this === page) return null;
        index(this);
        return page;
    }

    for (const target of [element, page]) {
        Object.defineProperties(target, {
            contains: { value: contains, writable: true, configurable: true, enumerable: true },
            isConnected: { get: connected, configurable: true, enumerable: true },
            ownerDocument: { get: owner, configurable: true, enumerable: true }
        });
    }
})
