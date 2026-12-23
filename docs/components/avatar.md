---
title: Avatar
group: Content
summary: A person or a group as a round picture or initials.
names: [Avatar, AvatarGroup, AvatarSize]
related: [icon, list-row]
since: 0.1.0
---

## When to use

- For the person a row or a message is about.
- Use `AvatarGroup` for the people who share something.

## When not to use

- For a thing or a place, use an icon.
- When the person does not matter for the task, leave it out.
- For something to tap, use a [`ListRow`](list-row.md) with the avatar before the name.

## Example

<!-- code: AvatarSample -->
```kotlin
Avatar("Noor Lind")
```
<!-- end -->

## Variants

![Three people, and six people as three circles and "+3"](images/avatar-groups-light.png)

<!-- code: AvatarGroupSample -->
```kotlin
AvatarGroup(listOf("Noor Lind", "Sam Berg", "Kai Holm", "Ada Vik", "Bo Dahl"), max = 3)
```
<!-- end -->

### Sizes

![Initials in three sizes](images/avatar-sizes-light.png)

Small in a line, large on a page about the person.

### Picture or initial

![A round picture, and the initial of someone with one name](images/avatar-with-a-picture-one-name-light.png)

Without a picture it shows the initials.

## Do and don't

- Do show the name beside it when there is room.
- Don't show more than four circles in a group. `max` counts the rest.

## Accessibility

- TalkBack reads the name. In a group it reads all of them, also those that are not shown.
- Beside the name in a row it is read twice. Give the avatar `Modifier.clearAndSetSemantics {}` there.
- The initials keep their size when the text of the phone grows.

## API

### Avatar

A person or a group as a round picture, or as initials when there is no `image`; TalkBack reads `name`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `name` | `String` | required | The person or group. TalkBack reads it, and the initials come from it. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `image` | `Painter?` | `null` | The picture; null shows the initials. |
| `size` | `AvatarSize` | `AvatarSize.Md` | How large it is. |

### AvatarGroup

Overlapping avatars of a few people; beyond `max` the last circle counts the rest.

| Name | Type | Default | What it does |
|---|---|---|---|
| `names` | `List<String>` | required | The people, in the order they show. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `max` | `Int` | `4` | The most circles, with the one that counts the rest. |
| `size` | `AvatarSize` | `AvatarSize.Md` | How large each circle is. |
| `image` | `@Composable (String) -> Painter?` | `{ null }` | The picture for a name; null shows the initials. |

### AvatarSize

How large an `Avatar` is; `Sm` fits in a line of text, `Lg` is for the top of a page.

Values: `Sm`, `Md`, `Lg`.
