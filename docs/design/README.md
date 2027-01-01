# Wisp design system

Use the renders for hierarchy and cohesion. Text requirements govern behavior. Generated labels, sample dates, third-party logos and placeholder branding are illustrative. No composite E1/E4 image exists. Use both references together.

## Shared rules

- Reference layout is a floating 1500 × 950 DIP window at 4K and 150% scaling. Test smaller windows and 5K. Use vector icons, system-scaled Segoe UI Variable, a 4 DIP rhythm and pixel-aligned edges. Keep text lines around 65–85 characters.
- Start with a 60 DIP rail, 380–420 DIP resizable list and 230 DIP folder panel. Comfortable, Standard and Compact rows start at 88, 68 and 48 DIPs. Allow growth for accessible text sizes. Preserve selection and scroll on density changes.
- Resolve theme, material and reading surface independently. Frosted Graphite is the default. Also offer Obsidian, Graphite, Daylight and System. Support Windows accent or custom color, adjustable tint, solid fallback and independent black, graphite or light reading surfaces. Keep mail text opaque and never export UI colors to recipients.
- Use one shared panel, toolbar, contact card, badge and focus style. Make transitions interruptible. Start at 120–140 ms for navigation, 180 ms for drawers and 240 ms for immersion. Respect reduced motion, high contrast and disabled transparency. Stop rendering at rest.
- On narrow windows show one pane and restore position on Back. Keep native controls and Snap behavior. In Settings retain the rail, support search and immediate reversible changes. Defer live preview.

## Reference gallery

### D1 · Inbox

Virtualize rows. Keep thread count distinct from unread dots. Show a full date in the reader even where the render shows only time.

![Inbox](renders/D1.png)

### D1.1 · Contact card

Hover after roughly 400 ms or activate by keyboard. Keep open on pointer entry, dismiss with Escape. Copy address, compose or search correspondence.

![Contact card](renders/D1.1.png)

### D2 · Folders

Temporary overlay by default. Pin to reserve space. Remember expansion and support drag to move.

![Folders](renders/D2.png)

### D3 · HTML mail

Original, Adaptive and Reader modes. Remember by sender or domain. Images shown assume permission or embedded content.

![HTML mail](renders/D3.png)

### D4.1 · Immersive reader

Separate unread pill and full localized timestamp. Escape restores the prior selection and scroll.

![Immersive reader](renders/D4.1.png)

### D5 · Inline reply

Bottom toolbar. Searchable Unicode emoji beside Send. Add the detach action missing from the render.

![Inline reply](renders/D5.png)

### D6 · Detached composer

Upper toolbar with emoji, To, CC, BCC and draft state. Outgoing file chips need preview and remove actions.

![Detached composer](renders/D6.png)

### E1 · Pinned reference

Use the resizable split only. One title bar. Left reference starts at 35 percent, right composer. Preserve independent scroll and zoom.

![Pinned reference](renders/E1.png)

### E4 · Reference drawer

Use this styling and Original, Thread, Files tabs in both states. Darken pinned tint. Allow explicit quotes and file drag. Hide for new mail and inline replies. Defer reversal and separate floating reference.

![Reference drawer](renders/E4.png)

### D7 · Settings

Sample settings only. Manual accent selection overrides system following. Hide transparency slider on solid materials.

![Settings](renders/D7.png)

### D8 · OLED

Also referred to as D9. Black surfaces and restrained chrome. Allow graphite reading surface.

![OLED](renders/D8.png)

### D · Original design baseline

Preserve the visual relationship between frosted navigation and graphite content. Later references refine interactions.

![Original design baseline](renders/D.png)
