import { bottomUpTransformerVisitor, definedTypeLinkNode, isNode } from 'codama';

/**
 * The Rust renderer turns every `optionTypeNode` into a Borsh `Option<T>`,
 * which takes one byte when the value is `None`. A fixed option, such as the
 * lookup table's `authority`, always takes its full size, so the Rust client
 * would read every field after it from the wrong offset.
 *
 * This visitor swaps fixed `Option<Address>` fields for the hand-written
 * `OptionalAddress` type in `clients/rust/src/hooked`, which reads and writes
 * the tag byte plus all 32 address bytes either way. It only runs for the
 * Rust client: the JS renderer already handles fixed options.
 */
export default function rustFixedOptionsVisitor() {
    return bottomUpTransformerVisitor([
        {
            select: '[optionTypeNode]',
            transform: node => {
                if (!node.fixed) return node;
                if (!isNode(node.item, 'publicKeyTypeNode')) {
                    throw new Error('Only fixed options of addresses have a Rust type in `hooked`.');
                }
                return definedTypeLinkNode('optionalAddress');
            },
        },
    ]);
}
