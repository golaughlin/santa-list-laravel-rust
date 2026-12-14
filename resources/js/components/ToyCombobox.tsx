import { useId, useState, type KeyboardEvent } from 'react';

interface Props {
    name: string;
    toys: string[];
    invalid?: boolean;
}

interface Option {
    value: string;
    label: string;
    isNew: boolean;
}

export default function ToyCombobox({ name, toys, invalid = false }: Props) {
    const listId = useId();
    const [query, setQuery] = useState('');
    const [open, setOpen] = useState(false);
    const [active, setActive] = useState(0);

    const options = optionsFor(toys, query);

    const choose = (option: Option) => {
        setQuery(option.value);
        setOpen(false);
    };

    const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            setOpen(true);
            const step = event.key === 'ArrowDown' ? 1 : -1;
            setActive((index) => (options.length === 0 ? 0 : (index + step + options.length) % options.length));
        } else if (event.key === 'Enter' && open && options[active]) {
            event.preventDefault();
            choose(options[active]);
        } else if (event.key === 'Escape') {
            setOpen(false);
        }
    };

    return (
        <div className="relative">
            <input
                name={name}
                value={query}
                onChange={(event) => {
                    setQuery(event.target.value);
                    setActive(0);
                    setOpen(true);
                }}
                onFocus={() => setOpen(true)}
                onClick={() => setOpen(true)}
                onBlur={() => setOpen(false)}
                onKeyDown={onKeyDown}
                role="combobox"
                aria-label="Toy"
                aria-expanded={open && options.length > 0}
                aria-controls={listId}
                aria-autocomplete="list"
                aria-activedescendant={open && options[active] ? `${listId}-${active}` : undefined}
                aria-invalid={invalid}
                autoComplete="off"
                placeholder="Pick a toy or type a new one"
                className="w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-sm dark:border-stone-700 dark:bg-stone-900"
            />

            {open && options.length > 0 && (
                <ul
                    id={listId}
                    role="listbox"
                    className="absolute z-10 mt-1 max-h-60 w-full overflow-y-auto rounded-md border border-stone-200 bg-white py-1 text-sm shadow-lg dark:border-stone-700 dark:bg-stone-900"
                >
                    {options.map((option, index) => (
                        <li
                            key={`${option.isNew}-${option.value}`}
                            id={`${listId}-${index}`}
                            role="option"
                            aria-selected={index === active}
                            onMouseDown={(event) => event.preventDefault()}
                            onClick={() => choose(option)}
                            onMouseEnter={() => setActive(index)}
                            className={`cursor-pointer px-3 py-2 ${
                                index === active ? 'bg-red-50 text-red-900 dark:bg-red-950 dark:text-red-100' : ''
                            } ${option.isNew ? 'border-t border-stone-100 font-medium dark:border-stone-800' : ''}`}
                        >
                            {option.label}
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

function optionsFor(toys: string[], query: string): Option[] {
    const search = query.trim().toLowerCase();
    const matches = toys
        .filter((toy) => toy.toLowerCase().includes(search))
        .map((toy) => ({ value: toy, label: toy, isNew: false }));

    const hasExactMatch = toys.some((toy) => toy.toLowerCase() === search);

    if (search === '' || hasExactMatch) {
        return matches;
    }

    return [...matches, { value: query.trim(), label: `Add "${query.trim()}" as a new toy`, isNew: true }];
}
