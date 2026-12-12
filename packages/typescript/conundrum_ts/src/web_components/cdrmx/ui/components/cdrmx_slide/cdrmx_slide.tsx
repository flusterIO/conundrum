import React, { type ReactNode } from "react";

interface CDRMXSlideProps {
  html: string;
}

export const CDRMXSlide = ({ html }: CDRMXSlideProps): ReactNode => {
  return <section className="w-full max-w-full h-full max-h-full"></section>;
};

CDRMXSlide.displayName = "CDRMXSlide";
