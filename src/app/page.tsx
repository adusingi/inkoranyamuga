import { Suspense } from "react";
import { SearchBox } from "@/components/search-box";

export default function HomePage() {
  return (
    <Suspense>
      <SearchBox />
    </Suspense>
  );
}
