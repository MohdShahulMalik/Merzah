use leptos::IntoView;
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn Nav() -> impl IntoView {
    let user_name = "Armaan Ali";

    let nav_link_class = "grid w-full min-h-[56px] content-center justify-items-center gap-1 px-1 py-2 text-xs font-medium text-foreground-600 rounded-xl transition-all duration-200 hover:text-sky-600 dark:hover:text-sky-400 aria-[current=page]:text-sky-700 dark:aria-[current=page]:text-sky-300 aria-[current=page]:font-semibold aria-[current=page]:bg-sky-50 dark:aria-[current=page]:bg-sky-400/10 sm:text-sm lg:aria-[current=page]:border-t-0 lg:flex lg:w-full lg:min-h-[44px] lg:items-center lg:justify-start lg:gap-4 lg:rounded-xl lg:px-4 lg:py-3 lg:text-base lg:hover:bg-sky-50 dark:hover:bg-sky-400/10 lg:aria-[current=page]:bg-sky-100 dark:lg:aria-[current=page]:bg-sky-400/10 lg:aria-[current=page]:shadow-sm";
    let mobile_account_button_class = "group grid w-full min-h-[56px] content-center justify-items-center gap-1 px-1 py-2 text-xs font-medium text-foreground-600 transition-colors duration-200 hover:text-sky-600 dark:hover:text-sky-400 sm:text-sm lg:hidden";
    let account_card_class = "flex w-full cursor-pointer items-center gap-3 rounded-2xl border border-stroke-muted bg-surface-700 px-4 py-3 text-foreground-600 shadow-sm transition-all duration-200 hover:border-sky-200 dark:hover:border-sky-400/30 hover:bg-sky-50 dark:hover:bg-sky-400/10 hover:text-sky-700 dark:hover:text-sky-300 hover:shadow-md";

    view! {
        <nav class = "fixed bottom-0 right-0 left-0 border-t border-stroke-muted bg-surface-700 shadow-lg lg:sticky lg:top-0 lg:flex lg:text-left lg:w-64 lg:shrink-0 lg:h-screen lg:flex-col lg:self-start lg:border-t-0 lg:border-r lg:py-6 lg:px-4 lg:shadow-md z-10">
            <div class="gap-2 mb-4 hidden lg:flex lg:pl-4 lg:p-3 lg:items-center lg:mb-6">
                <img class="w-auto h-10 rounded-full" src="/assets/logo.webp" />
                <img class="w-auto h-8" src="/assets/logo-text.webp" alt="Merzah <logo>" />
            </div>

            <ul class="flex min-w-0 justify-around text-foreground p-2 sm:gap-1 lg:flex-col lg:items-start lg:gap-2 lg:w-full lg:p-0">
                <li class="w-full">
                    <A
                        href="/home"
                        attr:class=nav_link_class
                    >
                        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="w-5 h-5 lg:w-6 lg:h-6">
                            <path d="M3 10.5l9-7.5 9 7.5v9.5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-9.5z"/>
                            <path d="M10 22v-6a2 2 0 1 1 4 0v6"/>
                        </svg>
                        <span>Home</span>
                    </A>
                </li>

                <li class="w-full">
                    <A
                        href="/mosques"
                        attr:class=nav_link_class
                    >
                        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="w-5 h-5 lg:w-6 lg:h-6">
                            <path d="M12 8c-2.2 0-4 1.8-4 4v10h8V12c0-2.2-1.8-4-4-4z"/>
                            <path d="M10 22v-4a2 2 0 1 1 4 0v4"/>
                            <path d="M5 22V12H4l2-3 2 3H7v10"/>
                            <path d="M19 22V12h1l-2-3-2 3h1v10"/>
                            <path d="M12 4v4"/>
                            <path d="M12 2a1.5 1.5 0 0 0 0 3"/>
                            <path d="M2 22h20"/>
                        </svg>
                        <span>Mosques</span>
                    </A>
                </li>

                <li class="w-full">
                    <A
                        href="/learn"
                        attr:class=nav_link_class
                    >
                        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="w-5 h-5 lg:w-6 lg:h-6">
                            <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z"/>
                            <path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z"/>
                            <path d="M12 7v14"/>
                        </svg>
                        <span>Learn</span>
                    </A>
                </li>

                <li class="w-full">
                    <A
                        href="/events"
                        attr:class=nav_link_class
                    >
                        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="w-5 h-5 lg:w-6 lg:h-6">
                            <rect x="3" y="4" width="18" height="18" rx="2" ry="2"></rect>
                            <line x1="16" y1="2" x2="16" y2="6"></line>
                            <line x1="8" y1="2" x2="8" y2="6"></line>
                            <line x1="3" y1="10" x2="21" y2="10"></line>
                            <path d="m12 13 1 2 2 1-2 1-1 2-1-2-2-1 2-1z"></path>
                        </svg>
                        <span>Events</span>
                    </A>
                </li>

                <li class="w-full lg:hidden">
                    <button
                        type="button"
                        class=mobile_account_button_class
                        aria-label="Open account options"
                    >
                        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5 transition-colors duration-200 group-hover:text-sky-600 dark:hover:text-sky-400">
                            <circle cx="12" cy="12" r="1" />
                            <circle cx="19" cy="12" r="1" />
                            <circle cx="5" cy="12" r="1" />
                        </svg>
                        <span>More</span>
                    </button>
                </li>
            </ul>

            <div class="max-lg:hidden lg:mt-auto lg:w-full">
                <div
                    class=account_card_class
                    role="button"
                    tabindex="0"
                >
                    <div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-full bg-sky-100 dark:bg-sky-400/10 text-sky-700 dark:text-sky-400">
                        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-6 w-6">
                            <path d="M20 21a8 8 0 0 0-16 0" />
                            <circle cx="12" cy="7" r="4" />
                        </svg>
                    </div>

                    <div class="min-w-0">
                        <p class="truncate text-sm font-semibold text-foreground-900">{user_name}</p>
                        <p class="truncate text-xs font-medium text-foreground-400">Account</p>
                    </div>
                </div>
            </div>
        </nav>
    }
}
